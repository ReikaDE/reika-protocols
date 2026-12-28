// SPDX-FileCopyrightText: 2026 ReikaDE contributors
// SPDX-License-Identifier: MIT

namespace Reika.Protocols;

/// <summary>
/// Reika DE's private Wayland protocols (<c>protocols/*.xml</c>), generated
/// with NWayland's generator into this namespace; the Rust crate generates
/// the same files. The upstream protocols they name are generated into
/// <c>Reika.Protocols.Wlr</c>.
/// </summary>
public static class Protocols
{
    /// <summary>The protocols in this build, by name (<c>reika_..._v1</c>).</summary>
    public static IReadOnlyList<string> Names { get; } = ["reika_displays_v1", "reika_shell_v1", "reika_window_preview_v1"];
}
