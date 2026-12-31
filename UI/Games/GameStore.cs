// GameStore.cs - saves and loads the game list
// in %AppData%\Aperture\Games.json.
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json;

namespace Aperture;

public static class GameStore
{
    private static readonly string FilePath = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),
        "Aperture", "Games.json");

    // Load: reads the saved games; calls JsonDocument.Parse and ReadGame.
    public static List<Game> Load()
    {
        if (!File.Exists(FilePath)) return new();
        using var document = JsonDocument.Parse(File.ReadAllText(FilePath));
        return document.RootElement.EnumerateArray().Select(ReadGame).ToList();
    }

    // ReadGame: reads one entry, old path-only ones get defaults; calls GetString or Deserialize.
    private static Game ReadGame(JsonElement entry) => entry.ValueKind == JsonValueKind.String
        ? new Game { GamePath = entry.GetString()! }
        : entry.Deserialize<Game>()!;

    // Save: writes the list; calls CreateDirectory and JsonSerializer.Serialize.
    public static void Save(IEnumerable<Game> games)
    {
        Directory.CreateDirectory(Path.GetDirectoryName(FilePath)!);
        File.WriteAllText(FilePath, JsonSerializer.Serialize(games));
    }
}