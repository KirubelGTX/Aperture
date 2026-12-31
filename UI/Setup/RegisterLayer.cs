// RegisterLayer.cs - tells Vulkan where Aperture is, by adding
// this build's Aperture.json to the registry.
using System;
using System.IO;
using Microsoft.Win32;

namespace Aperture;

internal static class RegisterLayer
{
    private const string KeyPath = @"SOFTWARE\Khronos\Vulkan\ExplicitLayers";
#if DEBUG
    private const string Build = "Debug";
#else
    private const string Build = "Release";
#endif

    // Run: registers this build's manifest, removes other Aperture ones; calls FindManifest, SetValue.
    public static void Run()
    {
        string? manifest = FindManifest();
        if (manifest is null) return;

        using RegistryKey key = Registry.LocalMachine.CreateSubKey(KeyPath);
        foreach (string name in key.GetValueNames())
        {
            if (name != manifest
                && name.Contains(@"\Layer\Manifest\", StringComparison.OrdinalIgnoreCase)
                && name.EndsWith(@"\Aperture.json", StringComparison.OrdinalIgnoreCase))
                key.DeleteValue(name);
        }
        key.SetValue(manifest, 0, RegistryValueKind.DWord);
    }

    // FindManifest: looks upward from the app's folder for this build's manifest; calls Path.Combine.
    private static string? FindManifest()
    {
        for (var folder = new DirectoryInfo(AppContext.BaseDirectory); folder is not null; folder = folder.Parent)
        {
            string path = Path.Combine(folder.FullName, "Layer", "Manifest", Build, "Aperture.json");
            if (File.Exists(path)) return path;
        }
        return null;
    }
}
