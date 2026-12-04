// SPDX-FileCopyrightText: 2026 ReikaDE contributors
// SPDX-License-Identifier: MIT

//! Reika DE's private Wayland protocols (`protocols/*.xml`), as Rust
//! bindings for clients (feature `client`) and the compositor (feature
//! `server`). C# programs get the same protocols from `Reika.Protocols`.
//!
//! There are no protocols yet; the first comes with the shell. A protocol is
//! added by putting its XML in `protocols/` and a module for it in
//! [`client`] and [`server`], as `tests/generated.rs` does for the test
//! protocol.

#![cfg_attr(docsrs, feature(doc_cfg))]

/// Client bindings.
#[cfg(feature = "client")]
pub mod client {
    /// The `wayland-client` these bindings are built with.
    pub use wayland_client;
}

/// Compositor bindings.
#[cfg(feature = "server")]
pub mod server {
    /// The `wayland-server` these bindings are built with.
    pub use wayland_server;
}
