// SPDX-FileCopyrightText: 2026 ReikaDE contributors
// SPDX-License-Identifier: MIT

//! The test protocol, generated for both sides as the crate does for real
//! protocols, and run: a client and a compositor on one connection. Error
//! enums must reach the client by value (the problem NWayland once had on
//! the C# side; `Reika.Protocols.Tests` checks that side).

use std::{
    os::unix::net::UnixStream,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

mod client {
    #![allow(missing_docs, dead_code, non_upper_case_globals)]
    // The generated code names the crate through `super`.
    #[allow(clippy::single_component_path_imports)]
    use wayland_client;

    pub mod __interfaces {
        wayland_scanner::generate_interfaces!("tests/protocols/reika_test_v1.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_client_code!("tests/protocols/reika_test_v1.xml");
}

mod server {
    #![allow(missing_docs, dead_code, non_upper_case_globals)]
    // The generated code names the crate through `super`.
    #[allow(clippy::single_component_path_imports)]
    use wayland_server;

    pub mod __interfaces {
        wayland_scanner::generate_interfaces!("tests/protocols/reika_test_v1.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_server_code!("tests/protocols/reika_test_v1.xml");
}

mod compositor {
    use super::server::{reika_test_manager_v1 as manager, reika_test_thing_v1 as thing};
    use wayland_server::{
        Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource, WEnum,
        backend::{ClientData, ClientId, DisconnectReason},
    };

    /// Four things at once at most, as the protocol says.
    const MOST: usize = 4;

    #[derive(Default)]
    pub struct State {
        things: Vec<thing::ReikaTestThingV1>,
    }

    pub struct Data;
    impl ClientData for Data {
        fn initialized(&self, _: ClientId) {}
        fn disconnected(&self, _: ClientId, _: DisconnectReason) {}
    }

    /// Pokes so far, per thing.
    #[derive(Default)]
    pub struct Pokes(std::sync::Mutex<u32>);

    impl GlobalDispatch<manager::ReikaTestManagerV1, ()> for State {
        fn bind(
            _: &mut Self,
            _: &DisplayHandle,
            _: &Client,
            resource: New<manager::ReikaTestManagerV1>,
            _: &(),
            init: &mut DataInit<'_, Self>,
        ) {
            init.init(resource, ());
        }
    }

    impl Dispatch<manager::ReikaTestManagerV1, ()> for State {
        fn request(
            state: &mut Self,
            _: &Client,
            resource: &manager::ReikaTestManagerV1,
            request: manager::Request,
            _: &(),
            _: &DisplayHandle,
            init: &mut DataInit<'_, Self>,
        ) {
            match request {
                manager::Request::GetThing { id, kind } => {
                    let made = init.init(id, Pokes::default());
                    state.things.retain(|t| t.is_alive());
                    if !matches!(kind, WEnum::Value(_)) {
                        resource.post_error(manager::Error::InvalidKind, "unknown kind");
                    } else if state.things.len() >= MOST {
                        resource.post_error(manager::Error::TooMany, "a fifth thing");
                    } else {
                        state.things.push(made);
                    }
                }
                manager::Request::Destroy => {}
            }
        }
    }

    impl Dispatch<thing::ReikaTestThingV1, Pokes> for State {
        fn request(
            _: &mut Self,
            _: &Client,
            resource: &thing::ReikaTestThingV1,
            request: thing::Request,
            pokes: &Pokes,
            _: &DisplayHandle,
            _: &mut DataInit<'_, Self>,
        ) {
            match request {
                thing::Request::Poke { flags, note } => {
                    let flags = match flags {
                        WEnum::Value(flags) if !flags.is_empty() => flags,
                        _ => return resource.post_error(thing::Error::NoFlags, "no flags"),
                    };
                    let mut count = pokes.0.lock().unwrap();
                    *count += 1;
                    resource.poked(flags, note, *count);
                }
                thing::Request::Destroy => {}
            }
        }
    }
}

mod program {
    use super::client::{reika_test_manager_v1 as manager, reika_test_thing_v1 as thing};
    use wayland_client::{Connection, Dispatch, QueueHandle, WEnum, protocol::wl_registry};

    #[derive(Default)]
    pub struct State {
        pub manager: Option<manager::ReikaTestManagerV1>,
        pub poked: Vec<(thing::Flags, String, u32)>,
    }

    impl Dispatch<wl_registry::WlRegistry, ()> for State {
        fn event(
            state: &mut Self,
            registry: &wl_registry::WlRegistry,
            event: wl_registry::Event,
            _: &(),
            _: &Connection,
            qh: &QueueHandle<Self>,
        ) {
            if let wl_registry::Event::Global { name, interface, .. } = event
                && interface == "reika_test_manager_v1"
            {
                state.manager = Some(registry.bind(name, 1, qh, ()));
            }
        }
    }

    impl Dispatch<manager::ReikaTestManagerV1, ()> for State {
        fn event(
            _: &mut Self,
            _: &manager::ReikaTestManagerV1,
            _: manager::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<thing::ReikaTestThingV1, ()> for State {
        fn event(
            state: &mut Self,
            _: &thing::ReikaTestThingV1,
            event: thing::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            if let thing::Event::Poked {
                flags: WEnum::Value(flags),
                note,
                count,
            } = event
            {
                state.poked.push((flags, note, count));
            }
        }
    }
}

/// A compositor with the test global on its own thread, and a client
/// connected to it.
struct Pair {
    connection: wayland_client::Connection,
    queue: wayland_client::EventQueue<program::State>,
    state: program::State,
    stop: Arc<AtomicBool>,
    server: Option<thread::JoinHandle<()>>,
}

impl Pair {
    fn new() -> Pair {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let server = thread::spawn(move || {
            let mut display = wayland_server::Display::<compositor::State>::new().unwrap();
            let mut handle = display.handle();
            handle.create_global::<compositor::State, server::reika_test_manager_v1::ReikaTestManagerV1, ()>(
                1,
                (),
            );
            handle.insert_client(theirs, Arc::new(compositor::Data)).unwrap();
            let mut state = compositor::State::default();
            while !stopping.load(Ordering::Relaxed) {
                display.dispatch_clients(&mut state).unwrap();
                let _ = display.flush_clients();
                thread::sleep(Duration::from_millis(1));
            }
        });
        let connection = wayland_client::Connection::from_socket(ours).unwrap();
        let mut queue = connection.new_event_queue();
        let mut state = program::State::default();
        connection.display().get_registry(&queue.handle(), ());
        queue.roundtrip(&mut state).unwrap();
        Pair {
            connection,
            queue,
            state,
            stop,
            server: Some(server),
        }
    }

    fn manager(&self) -> &client::reika_test_manager_v1::ReikaTestManagerV1 {
        self.state.manager.as_ref().expect("the test global")
    }

    /// The protocol error that ended the connection: code and interface.
    fn error(&mut self) -> (u32, String) {
        assert!(
            self.queue.roundtrip(&mut self.state).is_err(),
            "no protocol error"
        );
        let error = self.connection.protocol_error().expect("a protocol error");
        (error.code, error.object_interface)
    }
}

impl Drop for Pair {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(server) = self.server.take() {
            let _ = server.join();
        }
    }
}

use client::{reika_test_manager_v1::Kind, reika_test_thing_v1::Flags};

#[test]
fn requests_and_events_round_trip() {
    let mut pair = Pair::new();
    let qh = pair.queue.handle();
    let thing = pair.manager().get_thing(Kind::Fancy, &qh, ());
    thing.poke(Flags::Soft | Flags::Sideways, "こんにちは".into());
    thing.poke(Flags::Twice, String::new());
    pair.queue.roundtrip(&mut pair.state).unwrap();
    assert_eq!(
        pair.state.poked,
        [
            (Flags::Soft | Flags::Sideways, "こんにちは".into(), 1),
            (Flags::Twice, String::new(), 2)
        ]
    );
}

#[test]
fn error_enums_reach_the_client_by_value() {
    let mut pair = Pair::new();
    let qh = pair.queue.handle();
    for _ in 0..5 {
        pair.manager().get_thing(Kind::Plain, &qh, ());
    }
    let too_many = client::reika_test_manager_v1::Error::TooMany as u32;
    assert_eq!(too_many, 7);
    assert_eq!(pair.error(), (too_many, "reika_test_manager_v1".into()));

    let mut pair = Pair::new();
    let qh = pair.queue.handle();
    pair.manager()
        .get_thing(Kind::Plain, &qh, ())
        .poke(Flags::empty(), String::new());
    let no_flags = client::reika_test_thing_v1::Error::NoFlags as u32;
    assert_eq!(no_flags, 3);
    assert_eq!(pair.error(), (no_flags, "reika_test_thing_v1".into()));
}

#[test]
fn bitfields_keep_their_values() {
    assert_eq!(Flags::Soft.bits(), 1);
    assert_eq!(Flags::Twice.bits(), 2);
    assert_eq!(Flags::Sideways.bits(), 4);
    assert_eq!(Kind::Fancy as u32, 1);
}
