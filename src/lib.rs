// SPDX-FileCopyrightText: 2026 ReikaDE contributors
// SPDX-License-Identifier: MIT

//! Reika DE's private Wayland protocols (`protocols/*.xml`), as Rust
//! bindings for clients (feature `client`) and the compositor (feature
//! `server`). C# programs get the same protocols from `Reika.Protocols`.
//!
//! A protocol is added by putting its XML in `protocols/` and a module for
//! it in [`client`] and [`server`].
//!
//! - `reika_shell_v1`: what the desktop shell needs from the compositor
//!   (the launcher, the primary screen, and what window lists leave out).
//! - `reika_displays_v1`: what display settings need beside
//!   wlr-output-management (the primary screen, the VRR policy, the bit
//!   depth, fixed settings, and trials that revert by themselves).
//! - `reika_window_preview_v1`: live window previews that the compositor
//!   draws on the shell's surfaces.

#![cfg_attr(docsrs, feature(doc_cfg))]

/// Client bindings.
#[cfg(feature = "client")]
pub mod client {
    /// The `wayland-client` these bindings are built with.
    pub use wayland_client;

    /// `reika_shell_v1`.
    pub mod shell {
        #![allow(missing_docs, non_upper_case_globals, clippy::all)]
        // The generated code names these crates through `super`.
        #[allow(clippy::single_component_path_imports)]
        use wayland_client;
        use wayland_protocols_wlr::foreign_toplevel::v1::client::*;

        #[doc(hidden)]
        pub mod __interfaces {
            use wayland_protocols_wlr::foreign_toplevel::v1::client::__interfaces::*;
            wayland_scanner::generate_interfaces!("protocols/reika_shell_v1.xml");
        }
        use self::__interfaces::*;

        wayland_scanner::generate_client_code!("protocols/reika_shell_v1.xml");
    }
    /// `reika_displays_v1`.
    pub mod displays {
        #![allow(missing_docs, non_upper_case_globals, clippy::all)]
        // The generated code names these crates through `super`.
        #[allow(clippy::single_component_path_imports)]
        use wayland_client;
        use wayland_protocols_wlr::output_management::v1::client::*;

        #[doc(hidden)]
        pub mod __interfaces {
            use wayland_protocols_wlr::output_management::v1::client::__interfaces::*;
            wayland_scanner::generate_interfaces!("protocols/reika_displays_v1.xml");
        }
        use self::__interfaces::*;

        wayland_scanner::generate_client_code!("protocols/reika_displays_v1.xml");
    }

    /// `reika_window_preview_v1`.
    pub mod preview {
        #![allow(missing_docs, non_upper_case_globals, clippy::all)]
        // The generated code names these crates through `super`.
        #[allow(clippy::single_component_path_imports)]
        use wayland_client;
        use wayland_client::protocol::*;

        #[doc(hidden)]
        pub mod __interfaces {
            use wayland_client::protocol::__interfaces::*;
            wayland_scanner::generate_interfaces!("protocols/reika_window_preview_v1.xml");
        }
        use self::__interfaces::*;

        wayland_scanner::generate_client_code!("protocols/reika_window_preview_v1.xml");
    }
}

/// Compositor bindings.
#[cfg(feature = "server")]
pub mod server {
    /// The `wayland-server` these bindings are built with.
    pub use wayland_server;

    /// `reika_shell_v1`.
    pub mod shell {
        #![allow(missing_docs, non_upper_case_globals, clippy::all)]
        // The generated code names these crates through `super`.
        use wayland_protocols_wlr::foreign_toplevel::v1::server::*;
        #[allow(clippy::single_component_path_imports)]
        use wayland_server;

        #[doc(hidden)]
        pub mod __interfaces {
            use wayland_protocols_wlr::foreign_toplevel::v1::server::__interfaces::*;
            wayland_scanner::generate_interfaces!("protocols/reika_shell_v1.xml");
        }
        use self::__interfaces::*;

        wayland_scanner::generate_server_code!("protocols/reika_shell_v1.xml");
    }

    /// `reika_displays_v1`.
    pub mod displays {
        #![allow(missing_docs, non_upper_case_globals, clippy::all)]
        // The generated code names these crates through `super`.
        use wayland_protocols_wlr::output_management::v1::server::*;
        #[allow(clippy::single_component_path_imports)]
        use wayland_server;

        #[doc(hidden)]
        pub mod __interfaces {
            use wayland_protocols_wlr::output_management::v1::server::__interfaces::*;
            wayland_scanner::generate_interfaces!("protocols/reika_displays_v1.xml");
        }
        use self::__interfaces::*;

        wayland_scanner::generate_server_code!("protocols/reika_displays_v1.xml");
    }

    /// `reika_window_preview_v1`.
    pub mod preview {
        #![allow(missing_docs, non_upper_case_globals, clippy::all)]
        // The generated code names these crates through `super`.
        #[allow(clippy::single_component_path_imports)]
        use wayland_server;
        use wayland_server::protocol::*;

        #[doc(hidden)]
        pub mod __interfaces {
            use wayland_server::protocol::__interfaces::*;
            wayland_scanner::generate_interfaces!("protocols/reika_window_preview_v1.xml");
        }
        use self::__interfaces::*;

        wayland_scanner::generate_server_code!("protocols/reika_window_preview_v1.xml");
    }
}
