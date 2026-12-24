using System;
using System.IO;
using System.Runtime.InteropServices.WindowsRuntime;
using System.Threading.Tasks;
using Cunctum;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media.Imaging;
using Windows.Foundation;
using Windows.Graphics.Imaging;
using Windows.Storage.Streams;

namespace Check;

public sealed partial class Gallery : StackPanel
{
    public Gallery() => InitializeComponent();
}

public partial class App : Application
{
    private readonly StringWriter log = new();
    private Window? window;
    private byte[] pixels = [];
    private RenderTargetBitmap image = null!;

    public App()
    {
        InitializeComponent();
        UnhandledException += (_, e) => Finish($"FAILED {e.Exception}");
    }

    protected override async void OnLaunched(LaunchActivatedEventArgs args)
    {
        try
        {
            var gallery = new Gallery();
            window = new Window { Content = new ScrollViewer { Content = gallery } };
            window.Activate();
            await Task.Delay(3000);
            await Draw(gallery);

            Check(gallery, "filled button", gallery.Filled, 0.15, 0.5, 0x943E0D);
            Check(gallery, "outlined button", gallery.Outlined, 0.15, 0.5, 0xFFFFFF);
            Check(gallery, "disabled button", gallery.Disabled, 0.12, 0.5, 0xFAFAFA);
            Check(gallery, "avatar", gallery.Avatar.Content as FrameworkElement, 0.5, 0.1, 0x64B5F6);
            Check(gallery, "progress done", gallery.Progress, 0.25, 0.5, 0xA80A00);
            Check(gallery, "progress left", gallery.Progress, 0.75, 0.5, 0xFFEBEE);
            var (box, track) = (gallery.Checked, gallery.Volume);
            Check(gallery, "checked box", box, 4 / box.ActualWidth, 0.5, 0xA80A00);
            Check(gallery, "round corner of the box", box, 1 / box.ActualWidth, 0.5 - 9 / box.ActualHeight, 0xFFFFFF);
            Check(gallery, "slider done", track, 0.1, 0.5, 0xA80A00);
            Check(gallery, "slider left", track, 0.75, 0.5, 0xF5E7E6);
            Check(gallery, "round end of the slider", track, 1 - 1 / track.ActualWidth, 0.5 - 7 / track.ActualHeight, 0xFFFFFF);
            Check(gallery, "separator", gallery.Separator, 0.5, 0.5, 0xA80A00);
            Check(gallery, "token in XAML", gallery.Token, 0.5, 0.5, 0x943E0D);
            var heading = AutomationProperties.GetHeadingLevel((DependencyObject)gallery.Heading.Content);
            if (heading != AutomationHeadingLevel.Level1) log.WriteLine($"FAILED heading level: {heading}");

            // Options can change while the window is open.
            gallery.Outlined.Variant = CunctumButtonVariant.Filled;
            gallery.Disabled.IsEnabled = true;
            await Task.Delay(1000);
            await Draw(gallery);
            Check(gallery, "button that became filled", gallery.Outlined, 0.15, 0.5, 0x943E0D);
            Check(gallery, "button that became enabled", gallery.Disabled, 0.12, 0.5, 0x943E0D);
            Finish(log.ToString());
        }
        catch (Exception e)
        {
            Finish($"FAILED {e}");
        }
    }

    private async Task Draw(UIElement element)
    {
        image = new RenderTargetBitmap();
        await image.RenderAsync(element);
        pixels = (await image.GetPixelsAsync()).ToArray();
        using var stream = new InMemoryRandomAccessStream();
        var encoder = await BitmapEncoder.CreateAsync(BitmapEncoder.PngEncoderId, stream);
        encoder.SetPixelData(BitmapPixelFormat.Bgra8, BitmapAlphaMode.Premultiplied,
            (uint)image.PixelWidth, (uint)image.PixelHeight, 96, 96, pixels);
        await encoder.FlushAsync();
        using var file = File.Create("windows.png");
        stream.AsStreamForRead().CopyTo(file);
    }

    /// <summary>Compares the pixel at a relative position with a color from the CSS.</summary>
    private void Check(FrameworkElement root, string name, FrameworkElement? element, double x, double y, int expected)
    {
        if (element is null)
        {
            log.WriteLine($"FAILED {name}: not found");
            return;
        }
        var scale = image.PixelWidth / root.ActualWidth;
        var point = element.TransformToVisual(root).TransformPoint(new Point(element.ActualWidth * x, element.ActualHeight * y));
        var i = ((int)(point.Y * scale) * image.PixelWidth + (int)(point.X * scale)) * 4;
        var actual = pixels[i + 2] << 16 | pixels[i + 1] << 8 | pixels[i];
        if (actual != expected) log.WriteLine($"FAILED {name}: {actual:X6} is not {expected:X6}");
    }

    private static void Finish(string failures)
    {
        File.WriteAllText("windows.txt", failures.Length == 0 ? "all Windows checks passed" : failures);
        Environment.Exit(failures.Length == 0 ? 0 : 1);
    }
}
