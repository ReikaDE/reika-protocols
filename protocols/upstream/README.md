# Upstream protocols

Protocols that Reika's own protocols refer to, copied unchanged, because
NWayland's generator needs every interface that a protocol names. The Rust
bindings take them from their crates instead.

| File | From |
| --- | --- |
| `wlr-foreign-toplevel-management-unstable-v1.xml` | `wayland-protocols-wlr` 0.3.12 (`wlr-protocols/unstable/`) |
| `wlr-output-management-unstable-v1.xml` | `wayland-protocols-wlr` 0.3.12 (`wlr-protocols/unstable/`) |

Both bindings must agree on them: update a copy together with the crate's
version in `Cargo.toml`.
