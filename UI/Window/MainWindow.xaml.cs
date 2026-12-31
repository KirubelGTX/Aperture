// MainWindow.xaml.cs - shows the game list and handles Add game, Play, Settings and Erase.
using System;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Linq;
using System.Threading.Tasks;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace Aperture;

public sealed partial class MainWindow : Window
{
    private readonly ObservableCollection<Game> games = new(GameStore.Load());

    // MainWindow: builds the light window and fills the list; calls InitializeComponent.
    public MainWindow()
    {
        InitializeComponent();
        AppWindow.TitleBar.PreferredTheme = TitleBarTheme.Light;
        GamesList.ItemsSource = games;
    }

    // AddClicked: adds a game after its settings; calls PickGame, ShowSettings, GameStore.Save.
    private async void AddClicked(object sender, RoutedEventArgs e)
    {
        var path = await AddGame.PickGame(AppWindow.Id);
        if (path is null || games.Any(saved => saved.GamePath.Equals(path, StringComparison.OrdinalIgnoreCase))) return;
        var game = new Game { GamePath = path };
        if (!await ShowSettings(game)) return;
        games.Add(game);
        GameStore.Save(games);
    }

    // SettingsClicked: edits the row's game; calls ShowSettings and GameStore.Save.
    private async void SettingsClicked(object sender, RoutedEventArgs e)
    {
        if (sender is not Button { Tag: Game game }) return;
        if (await ShowSettings(game)) GameStore.Save(games);
    }

    // ShowSettings: opens the popup, keeps changes on Save; calls ShowAsync and CopyTo.
    private async Task<bool> ShowSettings(Game game)
    {
        var dialog = new SettingsDialog(game) { XamlRoot = Content.XamlRoot };
        if (await dialog.ShowAsync() != ContentDialogResult.Primary) return false;
        dialog.CopyTo(game);
        return true;
    }

    // PlayClicked: starts the row's game; calls PlayGame.Run, shows a dialog if it fails.
    private async void PlayClicked(object sender, RoutedEventArgs e)
    {
        if (sender is not Button { Tag: Game game }) return;
        try
        {
            PlayGame.Run(game);
        }
        catch (Win32Exception error)
        {
            var dialog = new ContentDialog
            {
                XamlRoot = Content.XamlRoot,
                Title = "Could not start the game",
                Content = error.Message,
                CloseButtonText = "OK",
            };
            await dialog.ShowAsync();
        }
    }

    // EraseClicked: asks first, then removes the row's game; calls GameStore.Save.
    private async void EraseClicked(object sender, RoutedEventArgs e)
    {
        if (sender is not Button { Tag: Game game }) return;
        var dialog = new ContentDialog
        {
            XamlRoot = Content.XamlRoot,
            Title = "Remove this game from the list?",
            Content = game.GamePath,
            PrimaryButtonText = "Remove",
            CloseButtonText = "Cancel",
            DefaultButton = ContentDialogButton.Close,
        };
        if (await dialog.ShowAsync() != ContentDialogResult.Primary) return;
        games.Remove(game);
        GameStore.Save(games);
    }
}