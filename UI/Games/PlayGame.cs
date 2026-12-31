// PlayGame.cs - starts a game with Aperture turned on.
using System.Diagnostics;
using System.IO;

namespace Aperture;

public static class PlayGame
{
    // Run: starts the .exe or .bat with VK_INSTANCE_LAYERS set; calls Process.Start.
    public static void Run(string path)
    {
        var start = new ProcessStartInfo(path)
        {
            UseShellExecute = false,
            WorkingDirectory = Path.GetDirectoryName(path)!,
        };
        start.Environment["VK_INSTANCE_LAYERS"] = "VK_LAYER_APERTURE";
        Process.Start(start);
    }
}