// App.xaml.cs - starts the app and opens the main window.
using Microsoft.UI.Xaml;

namespace Aperture;

public partial class App : Application
{
    private Window? mainWindow;

    // Loads the app styles.
    public App() => InitializeComponent();

    // Creates and shows the main window.
    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        mainWindow = new MainWindow();
        mainWindow.Activate();
    }
}
