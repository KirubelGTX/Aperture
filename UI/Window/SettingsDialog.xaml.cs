// SettingsDialog.xaml.cs - fills the settings popup
// from a game and writes the choices back.
using System.Globalization;
using System.IO;
using System.Linq;
using Microsoft.UI.Xaml.Controls;

namespace Aperture;

public sealed partial class SettingsDialog : ContentDialog
{
    // SettingsDialog: shows the game's values; calls InitializeComponent and GetFileNameWithoutExtension.
    public SettingsDialog(Game game)
    {
        InitializeComponent();
        Title = $"{Path.GetFileNameWithoutExtension(game.GamePath)} settings";
        ModeBox.SelectedIndex = game.Native ? 1 : 0;
        FpsBox.Value = game.Fps;
        WaitSwitch.IsOn = game.Wait;
        GlideSwitch.IsOn = game.Glide;
        HeightBox.SelectedItem = HeightBox.Items.Cast<ComboBoxItem>()
            .FirstOrDefault(item => (string)item.Tag == game.MinHeight.ToString(CultureInfo.InvariantCulture));
    }

    // CopyTo: writes the popup's choices into the game; calls IsNaN and int.Parse.
    public void CopyTo(Game game)
    {
        game.Native = ModeBox.SelectedIndex == 1;
        if (!double.IsNaN(FpsBox.Value)) game.Fps = FpsBox.Value;
        game.Wait = WaitSwitch.IsOn;
        game.Glide = GlideSwitch.IsOn;
        if (HeightBox.SelectedItem is ComboBoxItem { Tag: string height }) game.MinHeight = int.Parse(height, CultureInfo.InvariantCulture);
    }
}