$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class ShaderWinCapture {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc lpEnumFunc, IntPtr lParam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT r);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hWnd, IntPtr hdc, uint flags);

    public static IntPtr FindMainWindow(uint targetPid) {
        IntPtr found = IntPtr.Zero;
        int bestArea = 0;
        EnumWindows((hWnd, lParam) => {
            uint procId;
            GetWindowThreadProcessId(hWnd, out procId);
            if (procId == targetPid && IsWindowVisible(hWnd)) {
                RECT r;
                if (GetWindowRect(hWnd, out r)) {
                    int w = r.Right - r.Left;
                    int h = r.Bottom - r.Top;
                    int area = w * h;
                    if (w > 400 && h > 300 && area > bestArea) {
                        bestArea = area;
                        found = hWnd;
                    }
                }
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $repoRoot 'target\debug\shadercraft-app.exe'
if (-not (Test-Path $exe)) {
    $exe = Join-Path $repoRoot 'target\release\shadercraft-app.exe'
}
if (-not (Test-Path $exe)) {
    throw "Build shadercraft-app first (cargo build -p shadercraft-app)"
}
$outDir = Join-Path $repoRoot 'docs\screenshots'
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

$tmpDb = Join-Path ([System.IO.Path]::GetTempPath()) "shadercraft_shots.db"
if (Test-Path $tmpDb) { Remove-Item $tmpDb -Force }

$shots = @(
    @{ Name = 'dark'; Args = @('--db', $tmpDb, '--page', 'pbr') },
    @{ Name = 'light'; Args = @('--db', $tmpDb, '--light', '--page', 'graph') }
)

foreach ($s in $shots) {
    $outPng = Join-Path $outDir "$($s.Name).png"
    $proc = Start-Process -FilePath $exe -ArgumentList $s.Args -PassThru
    try {
        $hwnd = [IntPtr]::Zero
        for ($i = 0; $i -lt 40; $i++) {
            Start-Sleep -Milliseconds 250
            $hwnd = [ShaderWinCapture]::FindMainWindow([uint32]$proc.Id)
            if ($hwnd -ne [IntPtr]::Zero) { break }
        }
        if ($hwnd -eq [IntPtr]::Zero) {
            throw "Could not find visible ShaderCraft window for $($s.Name)"
        }
        Start-Sleep -Milliseconds 1500
        [ShaderWinCapture]::SetProcessDPIAware() | Out-Null
        $r = New-Object ShaderWinCapture+RECT
        [ShaderWinCapture]::GetWindowRect($hwnd, [ref]$r) | Out-Null
        $w = [Math]::Max(1, $r.Right - $r.Left)
        $h = [Math]::Max(1, $r.Bottom - $r.Top)
        $bmp = New-Object System.Drawing.Bitmap($w, $h)
        $g = [System.Drawing.Graphics]::FromImage($bmp)
        $hdc = $g.GetHdc()
        $ok = [ShaderWinCapture]::PrintWindow($hwnd, $hdc, 2)
        if (-not $ok) { [ShaderWinCapture]::PrintWindow($hwnd, $hdc, 0) | Out-Null }
        $g.ReleaseHdc($hdc)
        $bmp.Save($outPng, [System.Drawing.Imaging.ImageFormat]::Png)
        $g.Dispose()
        $bmp.Dispose()
        Write-Output "Captured $($s.Name).png ($w x $h, ok=$ok, bytes=$((Get-Item $outPng).Length))"
    } finally {
        if (-not $proc.HasExited) {
            Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
            Start-Sleep -Milliseconds 250
        }
    }
}
if (Test-Path $tmpDb) { Remove-Item $tmpDb -Force -ErrorAction SilentlyContinue }
