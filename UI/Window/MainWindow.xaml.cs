// MainWindow.xaml.cs - shows the game list and handles Add game and Play.
using System;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Linq;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace Aperture;

public sealed partial class MainWindow : Window
{
    private readonly ObservableCollection<string> games = new(GameStore.Load());

    // MainWindow: builds the window; calls InitializeComponent and fills the list.
    public MainWindow()
    {
        InitializeComponent();
        GamesList.ItemsSource = games;
    }

    // AddClicked: adds a new game; calls AddGame.PickGame and GameStore.Save.
    private async void AddClicked(object sender, RoutedEventArgs e)
    {
        var path = await AddGame.PickGame(AppWindow.Id);
        if (path is null || games.Contains(path, StringComparer.OrdinalIgnoreCase)) return;
        games.Add(path);
        GameStore.Save(games);
    }

    // PlayClicked: starts the row's game; calls PlayGame.Run, shows a dialog if it fails.
    private async void PlayClicked(object sender, RoutedEventArgs e)
    {
        if (sender is not Button { Tag: string path }) return;
        try
        {
            PlayGame.Run(path);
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
}