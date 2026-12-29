// SPDX-FileCopyrightText: 2026 ReikaDE contributors
// SPDX-License-Identifier: MIT

using Reika.Protocols.ReikaDisplaysV1;
using Reika.Protocols.ReikaShellV1;
using Reika.Protocols.ReikaWindowPreviewV1;
using Reika.Protocols.Tests.Generated.ReikaTestV1;
using Reika.Protocols.Wlr.WlrForeignToplevelManagementUnstableV1;
using Reika.Protocols.Wlr.WlrOutputManagementUnstableV1;
using NWayland.Protocols.Wayland;
using Xunit;
// The protocol and its interface have the same name.
using Preview = Reika.Protocols.ReikaWindowPreviewV1.ReikaWindowPreviewV1;

namespace Reika.Protocols.Tests;

/// <summary>
/// The test protocol as NWayland's generator builds it. Error values are 1 and
/// 7 (and 3 on the second interface), so a generator that numbers entries by
/// position instead of by value fails here.
/// </summary>
public class GeneratedTests
{
    [Fact]
    public void ErrorEnumsKeepTheirValues()
    {
        Assert.Equal(1u, (uint)ReikaTestManagerV1.ErrorEnum.InvalidKind);
        Assert.Equal(7u, (uint)ReikaTestManagerV1.ErrorEnum.TooMany);
        Assert.Equal(3u, (uint)ReikaTestThingV1.ErrorEnum.NoFlags);
    }

    [Fact]
    public void EnumsKeepTheirValues()
    {
        Assert.Equal(0u, (uint)ReikaTestManagerV1.KindEnum.Plain);
        Assert.Equal(1u, (uint)ReikaTestManagerV1.KindEnum.Fancy);
    }

    [Fact]
    public void BitfieldsAreFlags()
    {
        Assert.True(Attribute.IsDefined(typeof(ReikaTestThingV1.FlagsEnum), typeof(FlagsAttribute)));
        Assert.Equal(1u, (uint)ReikaTestThingV1.FlagsEnum.Soft);
        Assert.Equal(2u, (uint)ReikaTestThingV1.FlagsEnum.Twice);
        Assert.Equal(4u, (uint)ReikaTestThingV1.FlagsEnum.Sideways);
        var both = ReikaTestThingV1.FlagsEnum.Soft | ReikaTestThingV1.FlagsEnum.Sideways;
        Assert.Equal(5u, (uint)both);
    }

    [Fact]
    public void InterfacesHaveTheirNamesAndVersions()
    {
        Assert.Equal("reika_test_manager_v1", ReikaTestManagerV1.ProxyType.Interface.Name);
        Assert.Equal(1, ReikaTestManagerV1.ProxyType.Interface.Version);
        Assert.Equal("reika_test_thing_v1", ReikaTestThingV1.ProxyType.Interface.Name);
        Assert.Equal(1, ReikaTestThingV1.ProxyType.Interface.Version);
    }

    [Fact]
    public void TheLibraryListsItsProtocols() => Assert.Equal(["reika_displays_v1", "reika_shell_v1", "reika_window_preview_v1"], Protocols.Names);

    [Fact]
    public void TheShellProtocolNamesTheWindowListsHandles()
    {
        Assert.Equal("reika_shell_manager_v1", ReikaShellManagerV1.ProxyType.Interface.Name);
        Assert.Equal("reika_shell_window_v1", ReikaShellWindowV1.ProxyType.Interface.Name);
        Assert.Equal("zwlr_foreign_toplevel_handle_v1", ZwlrForeignToplevelHandleV1.ProxyType.Interface.Name);
        var getWindow = typeof(ReikaShellManagerV1).GetMethod("GetWindow")!;
        Assert.Contains(getWindow.GetParameters(), p => p.ParameterType == typeof(ZwlrForeignToplevelHandleV1));
    }

    [Fact]
    public void TheDisplaysProtocolNamesOutputManagementsObjects()
    {
        Assert.Equal("reika_displays_manager_v1", ReikaDisplaysManagerV1.ProxyType.Interface.Name);
        Assert.Equal("zwlr_output_head_v1", ZwlrOutputHeadV1.ProxyType.Interface.Name);
        var getHead = typeof(ReikaDisplaysManagerV1).GetMethod("GetHead")!;
        Assert.Contains(getHead.GetParameters(), p => p.ParameterType == typeof(ZwlrOutputHeadV1));
        var getConfiguration = typeof(ReikaDisplaysManagerV1).GetMethod("GetConfiguration")!;
        Assert.Contains(getConfiguration.GetParameters(), p => p.ParameterType == typeof(ZwlrOutputConfigurationV1));
        Assert.Equal(64u, (uint)ReikaDisplayHeadV1.SettingEnum.Primary);
        Assert.Equal(2u, (uint)ReikaDisplayHeadV1.VrrPolicyEnum.Fullscreen);
    }

    [Fact]
    public void VersionTwoMovesWindowsToDesktops()
    {
        var move = typeof(ReikaShellWindowV1).GetMethod("MoveToDesktop")!;
        Assert.Equal([typeof(uint)], move.GetParameters().Select(p => p.ParameterType));
    }

    [Fact]
    public void VersionFourHasTheSwitcher()
    {
        Assert.NotNull(typeof(ReikaShellManagerV1).GetMethod("GetSwitcher"));
        var select = typeof(ReikaShellSwitcherV1).GetMethod("Select")!;
        Assert.Equal([typeof(uint), typeof(string)], select.GetParameters().Select(p => p.ParameterType));
    }

    [Fact]
    public void VersionFiveHasTheOverviewAndPlaces()
    {
        const System.Reflection.BindingFlags events = System.Reflection.BindingFlags.NonPublic | System.Reflection.BindingFlags.Instance;
        Assert.NotNull(typeof(ReikaShellManagerV1.Listener).GetMethod("Overview", events));
        Assert.Equal(8, typeof(ReikaShellWindowV1.Listener).GetMethod("Place", events)!.GetParameters().Length);
    }

    [Fact]
    public void VersionSixHasTheSnapMenu()
    {
        Assert.NotNull(typeof(ReikaShellManagerV1).GetMethod("GetSnapMenu"));
        var choose = typeof(ReikaShellSnapMenuV1).GetMethod("Choose")!;
        Assert.Equal(Enumerable.Repeat(typeof(uint), 5), choose.GetParameters().Select(p => p.ParameterType));
        Assert.Equal(1u, (uint)ReikaShellSnapMenuV1.SourceEnum.Key);
    }

    [Fact]
    public void VersionSevenAsksForTheClipboardsHistory()
    {
        Assert.Equal(7, ReikaShellManagerV1.ProxyType.Interface.Version);
        Assert.Equal(7, ReikaShellWindowV1.ProxyType.Interface.Version);
        var events = System.Reflection.BindingFlags.Instance | System.Reflection.BindingFlags.NonPublic | System.Reflection.BindingFlags.Public;
        Assert.NotNull(typeof(ReikaShellManagerV1.Listener).GetMethod("Clipboard", events));
    }

    [Fact]
    public void PreviewsNameTheirHostAndTheirWindow()
    {
        Assert.Equal("reika_window_preview_manager_v1", ReikaWindowPreviewManagerV1.ProxyType.Interface.Name);
        Assert.Equal("reika_window_preview_v1", Preview.ProxyType.Interface.Name);
        var get = typeof(ReikaWindowPreviewManagerV1).GetMethod("GetPreview")!;
        Assert.Contains(get.GetParameters(), p => p.ParameterType == typeof(WlSurface));
        Assert.Contains(get.GetParameters(), p => p.ParameterType == typeof(string));
        Assert.Equal(0u, (uint)Preview.ErrorEnum.InvalidSize);
    }
}
