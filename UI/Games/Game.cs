// Game.cs - one saved game and its Aperture settings.
using System.IO;
using System.Text.Json.Serialization;

namespace Aperture;

public sealed class Game
{
    public string GamePath { get; set; } = "";

    // Name: the file name shown on the card; calls GetFileNameWithoutExtension.
    [JsonIgnore]
    public string Name => Path.GetFileNameWithoutExtension(GamePath);

    public bool Native { get; set; }
    public double Fps { get; set; } = 60;
    public bool Wait { get; set; }
    public bool Glide { get; set; }
    public int MinHeight { get; set; } = 540; // 0 means no limit
}