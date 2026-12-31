// GameStore.cs - saves and loads the game list
// in %AppData%\Aperture\Games.json.
using System;
using System.Collections.Generic;
using System.IO;
using System.Text.Json;

namespace Aperture;

public static class GameStore
{
    private static readonly string FilePath = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),
        "Aperture", "Games.json");

    // Load: reads the saved list; calls JsonSerializer.Deserialize.
    public static List<string> Load() => File.Exists(FilePath)
        ? JsonSerializer.Deserialize<List<string>>(File.ReadAllText(FilePath)) ?? new()
        : new();

    // Save: writes the list; calls CreateDirectory and JsonSerializer.Serialize.
    public static void Save(IEnumerable<string> games)
    {
        Directory.CreateDirectory(Path.GetDirectoryName(FilePath)!);
        File.WriteAllText(FilePath, JsonSerializer.Serialize(games));
    }
}