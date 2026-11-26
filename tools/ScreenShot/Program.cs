using System;
using System.Drawing;
using System.Windows.Forms;

const string AppPath = @"C:/Users/capad/WorkBuddy/2026-11-01-16-13-12/QrSnapRs/target/release/QrSnap.exe";
var screen = Screen.PrimaryScreen!.Bounds;
var p = System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(AppPath) { UseShellExecute = true });
Thread.Sleep(3000);
for (int attempt = 0; attempt < 6; attempt++)
{
    try
    {
        using var bmp = new Bitmap(screen.Width, screen.Height);
        using var g = Graphics.FromImage(bmp);
        g.CopyFromScreen(0, 0, 0, 0, bmp.Size);
        bmp.Save(@"C:/Users/capad/WorkBuddy/2026-11-01-16-13-12/screenshots/rs-main.png");
        Console.WriteLine("main window screenshot: OK");
        break;
    }
    catch { Thread.Sleep(500); if (attempt == 5) Console.WriteLine("screenshot failed"); }
}
try { p.Kill(); } catch { }
