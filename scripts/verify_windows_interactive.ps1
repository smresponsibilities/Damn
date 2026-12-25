param([Parameter(Mandatory=$true)][string]$Bin,[Parameter(Mandatory=$true)][string]$ShotDir,[string]$Prefix="prerelease")
$ErrorActionPreference="Stop"
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
Add-Type -ReferencedAssemblies System.Drawing @"
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Threading;
public static class JDInteractive {
 [StructLayout(LayoutKind.Sequential)] public struct POINT {public int X,Y;}
 [StructLayout(LayoutKind.Sequential)] public struct RECT {public int Left,Top,Right,Bottom;}
 [StructLayout(LayoutKind.Sequential)] public struct INPUT {public uint type;public UNION u;}
 [StructLayout(LayoutKind.Explicit)] public struct UNION {
  [FieldOffset(0)] public MOUSEINPUT mi;
  [FieldOffset(0)] public KEYBDINPUT ki;
 }
 [StructLayout(LayoutKind.Sequential)] public struct MOUSEINPUT {
  public int dx,dy;public uint mouseData,dwFlags,time;public UIntPtr extra;
 }
 [StructLayout(LayoutKind.Sequential)] public struct KEYBDINPUT {
  public ushort vk,scan;public uint flags,time;public UIntPtr extra;
 }
 [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
 [DllImport("user32.dll")] public static extern short GetAsyncKeyState(int key);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string cls,string title);
 [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(POINT p);
 [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
 [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hwnd,IntPtr after,int x,int y,int w,int h,uint flags);
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd,out RECT r);
 [DllImport("user32.dll")] public static extern IntPtr GetDC(IntPtr hwnd);
 [DllImport("user32.dll")] public static extern int ReleaseDC(IntPtr hwnd,IntPtr dc);
 [DllImport("user32.dll",SetLastError=true)] public static extern uint SendInput(uint count,INPUT[] inputs,int size);
 [DllImport("gdi32.dll")] public static extern bool BitBlt(IntPtr dst,int x,int y,int w,int h,IntPtr src,int sx,int sy,uint rop);
 static void Send(INPUT v) {
  if(SendInput(1,new[]{v},Marshal.SizeOf(typeof(INPUT)))!=1)throw new Exception("SendInput failed "+Marshal.GetLastWin32Error());
 }
 public static void Click(int x,int y) {
  if(!SetCursorPos(x,y))throw new Exception("SetCursorPos failed");
  Thread.Sleep(80);
  Send(new INPUT{type=0,u=new UNION{mi=new MOUSEINPUT{dwFlags=2}}});
  Thread.Sleep(60);
  Send(new INPUT{type=0,u=new UNION{mi=new MOUSEINPUT{dwFlags=4}}});
 }
 public static void Escape() {
  Send(new INPUT{type=1,u=new UNION{ki=new KEYBDINPUT{vk=27}}});
  Thread.Sleep(150);
  Console.WriteLine("interactive_escape_key_state_during_hold="+GetAsyncKeyState(27));
  Send(new INPUT{type=1,u=new UNION{ki=new KEYBDINPUT{vk=27,flags=2}}});
 }
 public static int[] Capture(IntPtr hwnd,string path) {
  RECT rc;if(!GetWindowRect(hwnd,out rc))throw new Exception("GetWindowRect failed");
  int w=rc.Right-rc.Left,h=rc.Bottom-rc.Top;
  using(var bmp=new Bitmap(w,h,PixelFormat.Format32bppArgb)) {
   using(var g=Graphics.FromImage(bmp)){
    IntPtr dst=g.GetHdc(),src=GetDC(IntPtr.Zero);
    try {if(!BitBlt(dst,0,0,w,h,src,rc.Left,rc.Top,0x40CC0020u))throw new Exception("BitBlt failed");}
    finally {ReleaseDC(IntPtr.Zero,src);g.ReleaseHdc(dst);}
   }
   bmp.Save(path,ImageFormat.Png);
   int fg=0,blue=0;
   for(int y=0;y<h;y+=2)for(int x=0;x<w;x+=2){
    Color c=bmp.GetPixel(x,y);
    if(c.B>=200&&c.G>=60&&c.G<=115&&c.R<=30)blue++;
    else if((c.R>=210&&c.G>=210&&c.B>=200)||(c.R>=215&&c.G<=90&&c.B<=70)||(c.R>=195&&c.G>=220&&c.B<=95))fg++;
   }
   return new[]{fg,blue};
  }
 }
}
"@
[void][JDInteractive]::SetProcessDPIAware()
New-Item -ItemType Directory -Force -Path $ShotDir | Out-Null
$work=Join-Path $env:RUNNER_TEMP "jd-interactive-$Prefix"
New-Item -ItemType Directory -Force -Path $work | Out-Null
$ready=Join-Path $work "ready.txt";$clicks=Join-Path $work "clicks.txt";$reset=Join-Path $work "reset.flag";$stop=Join-Path $work "stop.flag"
$targetScript=Join-Path $work "target.ps1"
@'
param($ready,$clicks,$reset,$stop)
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
$script:n=0
Set-Content $clicks "0"
$f=New-Object System.Windows.Forms.Form
$f.Text="JustDamnClickTarget"
$f.FormBorderStyle=[System.Windows.Forms.FormBorderStyle]::None
$f.StartPosition=[System.Windows.Forms.FormStartPosition]::CenterScreen
$f.Size=New-Object System.Drawing.Size(560,380)
$f.BackColor=[System.Drawing.Color]::FromArgb(0,85,255)
$f.ShowInTaskbar=$false
$f.add_MouseDown({$script:n++;Set-Content $clicks "$script:n"})
$f.add_Shown({$f.Activate();Set-Content $ready "$($f.Handle.ToInt64()),$($f.Left+[int]($f.Width/2)),$($f.Top+[int]($f.Height/2))"})
$t=New-Object System.Windows.Forms.Timer
$t.Interval=50
$t.add_Tick({
 if(Test-Path $reset){Remove-Item $reset -Force;$script:n=0;Set-Content $clicks "0"}
 if(Test-Path $stop){$t.Stop();$f.Close()}
})
$t.Start()
[System.Windows.Forms.Application]::Run($f)
'@ | Set-Content $targetScript -Encoding UTF8
function StartOverlay([string[]]$ArgsList) {
 $psi=New-Object System.Diagnostics.ProcessStartInfo
 $psi.FileName=$Bin
 $psi.Arguments=($ArgsList -join " ")
 $psi.UseShellExecute=$false
 $psi.CreateNoWindow=$true
 return [System.Diagnostics.Process]::Start($psi)
}
function AssertEscapeExit($proc,[string]$mode) {
 $exited=$proc.WaitForExit(3000)
 Write-Host "interactive_${mode}_escape_wait_exited=$exited"
 if(!$exited){throw "ESCAPE TIMEOUT ($mode): process still running after 3s"}
 $proc.Refresh()
 Write-Host "interactive_${mode}_escape_exit_code=$($proc.ExitCode)"
 if($proc.ExitCode -ne 0){throw "ESCAPE EXIT CODE FAILURE ($mode): $($proc.ExitCode)"}
}
function ReadClicks {if(Test-Path $clicks){return [int]((Get-Content $clicks -Raw).Trim())};return 0}
function ResetClicks {
 Set-Content $reset "1"
 for($i=0;$i -lt 30;$i++){if(!(Test-Path $reset) -and (ReadClicks) -eq 0){return};Start-Sleep -Milliseconds 50}
 throw "Click counter reset timed out"
}
function WaitOverlay {
 for($i=0;$i -lt 60;$i++){
  $h=[JDInteractive]::FindWindowW("JustDamnOverlayWindow","just-damn")
  if($h -ne [IntPtr]::Zero){return $h}
  Start-Sleep -Milliseconds 100
 }
 throw "Overlay HWND not found"
}
$target=Start-Process powershell.exe -ArgumentList @("-NoProfile","-STA","-File",$targetScript,$ready,$clicks,$reset,$stop) -PassThru
try {
 for($i=0;$i -lt 80 -and !(Test-Path $ready);$i++){Start-Sleep -Milliseconds 100}
 if(!(Test-Path $ready)){throw "Target window not ready"}
 $parts=(Get-Content $ready -Raw).Trim().Split(",")
 $targetHwnd=[IntPtr]([int64]$parts[0]);$cx=[int]$parts[1];$cy=[int]$parts[2]
 $pt=New-Object JDInteractive+POINT;$pt.X=$cx;$pt.Y=$cy
 [void][JDInteractive]::SetForegroundWindow($targetHwnd)
 Start-Sleep -Milliseconds 250
 [JDInteractive]::Click($cx,$cy);Start-Sleep -Milliseconds 300
 $base=ReadClicks
 Write-Host "interactive_baseline_clicks=$base"
 if($base -lt 1){throw "Baseline target did not receive SendInput click"}
 if(![JDInteractive]::SetWindowPos($targetHwnd,[IntPtr]::Zero,0,0,0,0,0x0043)){throw "Target SetWindowPos failed"}
 $pre=[JDInteractive]::Capture($targetHwnd,(Join-Path $ShotDir "$Prefix-win-pre-overlay.png"))
 Write-Host "interactive_pre_blue=$($pre[1])"
 if($pre[1] -lt 5000){throw "Target blue pixels missing before overlay"}
 ResetClicks
 $p=StartOverlay @("--duration","12","--interval","120")
 try {
  $hwnd=WaitOverlay
  if(![JDInteractive]::SetWindowPos($targetHwnd,[IntPtr]::Zero,0,0,0,0,0x0043)){throw "Target Z-order adjustment failed"}
  Start-Sleep -Milliseconds 1100
  $png=Join-Path $ShotDir "$Prefix-win-clickthrough-over-app.png"
  $pixels=[JDInteractive]::Capture($hwnd,$png)
  Write-Host "interactive_transparent_fg=$($pixels[0]) underlying_blue=$($pixels[1])"
  if($pixels[1] -lt 5000){Write-Host "Transparent over-app blue below threshold; inspecting RGB distribution"
   $rect=New-Object JDInteractive+RECT
   if([JDInteractive]::GetWindowRect($targetHwnd,[ref]$rect)){
    $top=Join-Path $ShotDir "$Prefix-win-blue-diagnostic.png"
    $sample=[JDInteractive]::Capture($targetHwnd,$top)
    Write-Host "interactive_target_rect_blue=$($sample[1]) diagnostic=$top"
   }
  }
  if($pixels[0] -lt 125 -or $pixels[1] -lt 5000){throw "Transparent over-app pixels missing"}
  $hit=[JDInteractive]::WindowFromPoint($pt)
  Write-Host "interactive_clickthrough_hwnd_match=$($hit -eq $targetHwnd)"
  if($hit -ne $targetHwnd){throw "Click-through hit-test failed"}
  [JDInteractive]::Click($cx,$cy);Start-Sleep -Milliseconds 300
  $count=ReadClicks;Write-Host "interactive_clickthrough_delivered=$count"
  if($count -lt 1){throw "Target did not receive click through overlay"}
  [JDInteractive]::Escape()
  AssertEscapeExit $p "transparent"
  Write-Host "interactive_transparent_escape=PASSED"
 } finally {if(!$p.HasExited){$p.Kill()}}
 ResetClicks
 [void][JDInteractive]::SetForegroundWindow($targetHwnd)
 $p=StartOverlay @("--duration","12","--interval","120","--opaque","--block-clicks")
 try {
  $hwnd=WaitOverlay;Start-Sleep -Milliseconds 600
  $hit=[JDInteractive]::WindowFromPoint($pt)
  Write-Host "interactive_blocking_hwnd_match=$($hit -eq $hwnd)"
  if($hit -ne $hwnd){throw "Block-clicks hit-test failed"}
  [JDInteractive]::Click($cx,$cy);Start-Sleep -Milliseconds 350
  $count=ReadClicks;Write-Host "interactive_blocking_delivered=$count"
  if($count -ne 0){throw "Click leaked through blocking overlay"}
  [JDInteractive]::Escape()
  AssertEscapeExit $p "blocking"
  Write-Host "interactive_blocking_escape=PASSED"
 } finally {if(!$p.HasExited){$p.Kill()}}
} finally {
 Set-Content $stop "1"
 if(!$target.WaitForExit(3000)){$target.Kill()}
}
