// RegisterLayer.cs - tells Vulkan where Aperture is,
// by adding Aperture.json to the registry if missing.
using System;
using System.IO;
using Microsoft.Win32;

namespace Aperture;

internal static class RegisterLayer
{
    private const string KeyPath = @"SOFTWARE\Khronos\Vulkan\ExplicitLayers";

    // Adds the manifest to the registry unless it is already there.
    public static void Run()
    {
        string? manifest = FindManifest();
        if (manifest is null) return;

        using RegistryKey key = Registry.LocalMachine.CreateSubKey(KeyPath);
        if (key.GetValue(manifest) is null)
            key.SetValue(manifest, 0, RegistryValueKind.DWord);
    }

    // Looks upward from the app's folder for the layer manifest.
    private static string? FindManifest()
    {
        for (var folder = new DirectoryInfo(AppContext.BaseDirectory); folder is not null; folder = folder.Parent)
        {
            string path = Path.Combine(folder.FullName, "Layer", "Manifest", "Aperture.json");
            if (File.Exists(path)) return path;
        }
        return null;
    }
}