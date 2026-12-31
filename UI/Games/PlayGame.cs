// PlayGame.cs - starts a game with Aperture turned on.
using System.Diagnostics;
using System.Globalization;
using System.IO;

namespace Aperture;

public static class PlayGame
{
    // Run: starts the .exe or .bat with Aperture and its settings; calls Process.Start.
    public static void Run(Game game)
    {
        var start = new ProcessStartInfo(game.GamePath)
        {
            UseShellExecute = false,
            WorkingDirectory = Path.GetDirectoryName(game.GamePath)!,
        };
        start.Environment["VK_INSTANCE_LAYERS"] = "VK_LAYER_APERTURE";
        start.Environment["APERTURE_MODE"] = game.Native ? "native" : "stretch";
        start.Environment["APERTURE_FPS"] = game.Fps.ToString(CultureInfo.InvariantCulture);
        start.Environment["APERTURE_WAIT"] = game.Wait ? "on" : "off";
        start.Environment["APERTURE_GLIDE"] = game.Glide ? "on" : "off";
        start.Environment["APERTURE_MIN_HEIGHT"] = game.MinHeight.ToString(CultureInfo.InvariantCulture);
        Process.Start(start);
    }
}