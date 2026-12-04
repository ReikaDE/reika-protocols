// SPDX-FileCopyrightText: 2026 ReikaDE contributors
// SPDX-License-Identifier: MIT

//! Rules every protocol XML follows (`protocols/`, and the test protocol in
//! `tests/protocols/`). Each rule says why in its message.

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

use quick_xml::{Reader, events::Event};

/// An XML element, enough of it for the rules.
#[derive(Debug, Default)]
struct Element {
    name: String,
    attributes: HashMap<String, String>,
    children: Vec<Element>,
    text: String,
}

impl Element {
    fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes.get(name).map(String::as_str)
    }

    fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> + use<'a> {
        self.children.iter().filter(move |c| c.name == name)
    }

    fn first(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|c| c.name == name)
    }
}

fn parse(path: &Path) -> Element {
    let text = fs::read_to_string(path).unwrap();
    let mut reader = Reader::from_str(&text);
    let mut stack = vec![Element::default()];
    let element = |e: &quick_xml::events::BytesStart| Element {
        name: String::from_utf8(e.name().as_ref().to_vec()).unwrap(),
        attributes: e
            .attributes()
            .map(|a| {
                let a = a.unwrap();
                let value = a
                    .normalized_value(quick_xml::XmlVersion::Explicit1_0)
                    .unwrap()
                    .into_owned();
                (String::from_utf8(a.key.as_ref().to_vec()).unwrap(), value)
            })
            .collect(),
        ..Element::default()
    };
    loop {
        match reader
            .read_event()
            .unwrap_or_else(|e| panic!("{}: not XML: {e}", path.display()))
        {
            Event::Start(e) => stack.push(element(&e)),
            Event::Empty(e) => {
                let made = element(&e);
                stack.last_mut().unwrap().children.push(made);
            }
            Event::End(_) => {
                let done = stack.pop().unwrap();
                stack.last_mut().unwrap().children.push(done);
            }
            Event::Text(t) => stack.last_mut().unwrap().text.push_str(&t.decode().unwrap()),
            Event::Eof => break,
            _ => {}
        }
    }
    let mut root = stack.pop().unwrap();
    assert_eq!(root.children.len(), 1, "{}: one root element", path.display());
    root.children.pop().unwrap()
}

fn files() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for folder in ["protocols", "tests/protocols"] {
        let Ok(entries) = fs::read_dir(root.join(folder)) else {
            continue;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "xml") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

fn is_snake_case(name: &str) -> bool {
    !name.is_empty()
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// The `_vN` at the end of a name.
fn version_suffix(name: &str) -> Option<&str> {
    let at = name.rfind("_v")?;
    let digits = &name[at + 2..];
    (!digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())).then_some(&name[at..])
}

/// Every problem in one protocol file.
fn problems(path: &Path) -> Vec<String> {
    let protocol = parse(path);
    let mut problems = Vec::new();
    let mut problem = |p: String| problems.push(p);

    let name = protocol.attribute("name").unwrap_or_default();
    if protocol.name != "protocol" {
        problem(format!("the root element is <{}>, not <protocol>", protocol.name));
    }
    if path.file_stem().and_then(|s| s.to_str()) != Some(name) {
        problem(format!("the file name is not the protocol's name ({name}.xml)"));
    }
    if !name.starts_with("reika_") || !is_snake_case(name) {
        problem(format!("the protocol {name:?} is not reika_snake_case"));
    }
    let Some(suffix) = version_suffix(name) else {
        problem(format!(
            "the protocol {name:?} does not end in _vN (incompatible changes get a new name)"
        ));
        return problems;
    };
    let copyright = protocol
        .first("copyright")
        .map(|c| c.text.as_str())
        .unwrap_or_default();
    if !copyright.contains("SPDX-FileCopyrightText:") || !copyright.contains("SPDX-License-Identifier: MIT") {
        problem("the copyright has no SPDX lines for MIT (REUSE reads them)".into());
    }
    if protocol.first("description").is_none() {
        problem("the protocol has no description".into());
    }

    // Enums by "interface.enum", for the enum attributes of arguments.
    let mut enums: HashMap<String, bool> = HashMap::new();
    for interface in protocol.all("interface") {
        let iname = interface.attribute("name").unwrap_or_default();
        for e in interface.all("enum") {
            let bitfield = e.attribute("bitfield") == Some("true");
            enums.insert(
                format!("{iname}.{}", e.attribute("name").unwrap_or_default()),
                bitfield,
            );
        }
    }

    let mut interfaces = HashSet::new();
    for interface in protocol.all("interface") {
        let iname = interface.attribute("name").unwrap_or_default();
        let at = |what: &str| format!("{iname}: {what}");
        if !interfaces.insert(iname) {
            problem(at("defined twice"));
        }
        if !iname.starts_with("reika_") || !is_snake_case(iname) || !iname.ends_with(suffix) {
            problem(at(&format!(
                "not reika_snake_case ending in {suffix}, as the protocol"
            )));
        }
        let version: u32 = interface
            .attribute("version")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        if version == 0 {
            problem(at("no version of 1 or more"));
        }
        if interface.first("description").is_none() {
            problem(at("no description"));
        }
        if !interface
            .all("request")
            .any(|r| r.attribute("type") == Some("destructor"))
        {
            problem(at(
                "no destructor request (clients must be able to let go of every object)",
            ));
        }

        let mut members = HashSet::new();
        for message in interface
            .children
            .iter()
            .filter(|c| c.name == "request" || c.name == "event")
        {
            let mname = message.attribute("name").unwrap_or_default();
            let at = |what: &str| format!("{iname}.{mname}: {what}");
            if !is_snake_case(mname) {
                problem(at("not snake_case"));
            }
            if !members.insert((message.name.clone(), mname)) {
                problem(at("defined twice"));
            }
            if message.first("description").is_none() {
                problem(at("no description"));
            }
            let since: u32 = message
                .attribute("since")
                .and_then(|v| v.parse().ok())
                .unwrap_or(1);
            if since > version {
                problem(at(&format!(
                    "since {since} is newer than the interface's version {version}"
                )));
            }
            for arg in message.all("arg") {
                let aname = arg.attribute("name").unwrap_or_default();
                let at = |what: &str| format!("{iname}.{mname}({aname}): {what}");
                if !is_snake_case(aname) {
                    problem(at("not snake_case"));
                }
                if arg.attribute("summary").is_none() {
                    problem(at("no summary"));
                }
                let kind = arg.attribute("type").unwrap_or_default();
                if matches!(kind, "object" | "new_id")
                    && arg.attribute("interface").is_none()
                    && !(kind == "new_id" && mname == "bind")
                {
                    problem(at("an object without an interface (bindings cannot type it)"));
                }
                if let Some(e) = arg.attribute("enum") {
                    let full = if e.contains('.') {
                        e.to_string()
                    } else {
                        format!("{iname}.{e}")
                    };
                    match enums.get(&full) {
                        None if full.starts_with("reika_") => problem(at(&format!("no enum {full}"))),
                        Some(_) if kind != "uint" && kind != "int" => {
                            problem(at("an enum argument that is not uint or int"))
                        }
                        Some(true) if kind != "uint" => problem(at("a bitfield argument that is not uint")),
                        _ => {}
                    }
                }
            }
        }

        for e in interface.all("enum") {
            let ename = e.attribute("name").unwrap_or_default();
            let at = |what: &str| format!("{iname}.{ename}: {what}");
            if !is_snake_case(ename) {
                problem(at("not snake_case"));
            }
            if e.first("description").is_none() {
                problem(at("no description"));
            }
            let mut values = HashSet::new();
            let mut names = HashSet::new();
            for entry in e.all("entry") {
                let ename = entry.attribute("name").unwrap_or_default();
                let at = |what: &str| format!("{iname}.{}.{ename}: {what}", e.attribute("name").unwrap());
                if !names.insert(ename) {
                    problem(at("defined twice"));
                }
                let value = entry.attribute("value").unwrap_or_default();
                let parsed = match value.strip_prefix("0x") {
                    Some(hex) => u32::from_str_radix(hex, 16).ok(),
                    None => value.parse::<u32>().ok(),
                };
                match parsed {
                    None => problem(at(&format!("the value {value:?} is not a number"))),
                    Some(v) if !values.insert(v) => problem(at(&format!("the value {v} is used twice"))),
                    _ => {}
                }
                if entry.attribute("summary").is_none() && entry.first("description").is_none() {
                    problem(at("no summary"));
                }
            }
        }
    }
    problems
}

#[test]
fn every_protocol_follows_the_rules() {
    let files = files();
    assert!(
        !files.is_empty(),
        "no protocol files found, not even the test protocol"
    );
    let mut all = Vec::new();
    for path in &files {
        for p in problems(path) {
            all.push(format!("{}: {p}", path.display()));
        }
    }
    assert!(all.is_empty(), "\n{}", all.join("\n"));
}

/// The rules themselves: a protocol that breaks each of them.
#[test]
fn a_bad_protocol_breaks_every_rule() {
    let dir = std::env::temp_dir().join(format!("reika-protocols-check-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("other_name.xml");
    fs::write(
        &path,
        r#"<protocol name="Bad_Thing">
  <interface name="wl_thing" version="1">
    <request name="poke" since="2">
      <arg name="x" type="uint" enum="missing"/>
      <arg name="o" type="object"/>
    </request>
    <enum name="error">
      <entry name="a" value="1"/>
      <entry name="b" value="1"/>
    </enum>
  </interface>
</protocol>"#,
    )
    .unwrap();
    let found = problems(&path);
    fs::remove_dir_all(&dir).unwrap();
    for expected in [
        "the file name is not the protocol's name",
        "is not reika_snake_case",
        "does not end in _vN",
    ] {
        assert!(
            found.iter().any(|p| p.contains(expected)),
            "{expected:?} not in {found:#?}"
        );
    }

    // With a good name, the rest is reached.
    let dir = std::env::temp_dir().join(format!("reika-protocols-check2-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("reika_bad_v1.xml");
    fs::write(
        &path,
        r#"<protocol name="reika_bad_v1">
  <interface name="wl_thing" version="1">
    <request name="poke" since="2">
      <arg name="x" type="uint" enum="missing"/>
      <arg name="o" type="object"/>
    </request>
    <enum name="error">
      <entry name="a" value="1"/>
      <entry name="b" value="1"/>
    </enum>
  </interface>
</protocol>"#,
    )
    .unwrap();
    let found = problems(&path);
    fs::remove_dir_all(&dir).unwrap();
    for expected in [
        "no SPDX lines",
        "the protocol has no description",
        "wl_thing: not reika_snake_case ending in _v1",
        "wl_thing: no description",
        "no destructor request",
        "wl_thing.poke: no description",
        "since 2 is newer",
        "wl_thing.poke(x): no summary",
        "wl_thing.poke(o): an object without an interface",
        "the value 1 is used twice",
        "wl_thing.error.a: no summary",
    ] {
        assert!(
            found.iter().any(|p| p.contains(expected)),
            "{expected:?} not in {found:#?}"
        );
    }
}
