// SPDX-FileCopyrightText: 2026 ReikaDE contributors
// SPDX-License-Identifier: MIT

namespace Reika.Protocols;

/// <summary>
/// Reika DE's private Wayland protocols (<c>protocols/*.xml</c>), generated
/// with NWayland's generator into this namespace; the Rust crate generates
/// the same files. There are none yet: the first comes with the shell.
/// </summary>
public static class Protocols
{
    /// <summary>The protocols in this build, by name (<c>reika_..._v1</c>).</summary>
    public static IReadOnlyList<string> Names { get; } = [];
}
