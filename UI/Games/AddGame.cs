// AddGame.cs - lets the user pick a game .exe or .bat file.
using System;
using System.Threading.Tasks;
using Microsoft.UI;
using Microsoft.Windows.Storage.Pickers;

namespace Aperture;

public static class AddGame
{
    // PickGame: opens the file picker; calls FileOpenPicker, returns the path or null.
    public static async Task<string?> PickGame(WindowId window)
    {
        var picker = new FileOpenPicker(window);
        picker.FileTypeFilter.Add(".exe");
        picker.FileTypeFilter.Add(".bat");
        var file = await picker.PickSingleFileAsync();
        return file?.Path;
    }
}