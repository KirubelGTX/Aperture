// App.xaml.cs - registers the layer, then opens the main window.
using Microsoft.UI.Xaml;

namespace Aperture;

public partial class App : Application
{
    private Window? mainWindow;

    // Loads the app styles.
    public App() => InitializeComponent();

    // Registers the layer, then creates and shows the main window.
    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        RegisterLayer.Run();
        mainWindow = new MainWindow();
        mainWindow.Activate();
    }
}