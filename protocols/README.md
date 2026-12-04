# Protocols

Reika's private Wayland protocols, one XML file each, named after the
protocol (`reika_<name>_v<N>.xml`). Both bindings are generated from here:
the Rust crate with `wayland-scanner`, and `Reika.Protocols` with NWayland's
generator. `cargo test` checks every file against the rules in
`tests/checks.rs`.

An incompatible change is a new protocol with a higher `_vN`; a compatible
one raises the interface version and marks new messages with `since`.
