#requires -Version 7.2
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Stage)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
# Use the actual build's multi-size icon and draw the studio's violet waves
# at high DPI. Keep every generated bitmap out of the source tree.
function Get-Color([string]$Hex) { [Drawing.ColorTranslator]::FromHtml($Hex) }
$icon=[Drawing.Icon]::new((Join-Path $Stage 'Rift.ico'),128,128)
$logo=$icon.ToBitmap()
$surface=[Drawing.Bitmap]::new(492,942)
$g=[Drawing.Graphics]::FromImage($surface)
try {
    $logo.Save((Join-Path $Stage 'Mark.png'),[Drawing.Imaging.ImageFormat]::Png)
    $g.SmoothingMode=[Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.InterpolationMode=[Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.TextRenderingHint=[Drawing.Text.TextRenderingHint]::AntiAliasGridFit
    $rect=[Drawing.Rectangle]::new(0,0,492,942)
    $ink=[Drawing.Drawing2D.LinearGradientBrush]::new($rect,(Get-Color '#121124'),(Get-Color '#312362'),[single]68)
    $g.FillRectangle($ink,$rect)
    $ink.Dispose()
    # Broad, curved layers are clipped to the left-hand wizard panel.
    foreach ($row in @(
        @(0,490,'#1D193F','#523A95'),@(45,485,'#352070','#7D49D8'),
        @(120,474,'#8C5DFA','#613CCA'),@(155,493,'#C797FF','#5B7BFC'),
        @(174,490,'#6445CA','#33257A'),@(232,512,'#291459','#1E204E'),
        @(405,505,'#514FEF','#593AAB'),@(424,515,'#75BBFD','#986CFF'),
        @(445,522,'#493398','#342566'),@(487,505,'#221C52','#13152C'))) {
        $offset=[int]$row[0]
        $y=[int]$row[1]
        $wave=[Drawing.Drawing2D.GraphicsPath]::new()
        $wave.AddBezier(-60,(665+$offset),120,(258+$offset),360,($y+$offset+117),552,(258+[int]($offset*0.42)))
        $wave.AddLine(552,1150,-60,1150)
        $wave.CloseFigure()
        $fill=[Drawing.Drawing2D.LinearGradientBrush]::new($rect,(Get-Color $row[2]),(Get-Color $row[3]),[single]14)
        $g.FillPath($fill,$wave)
        $fill.Dispose()
        $wave.Dispose()
    }
    $g.DrawImage($logo,[Drawing.Rectangle]::new(162,122,168,168))
    $font=[Drawing.Font]::new('Segoe UI',76,[Drawing.FontStyle]::Bold,[Drawing.GraphicsUnit]::Pixel)
    $align=[Drawing.StringFormat]::new()
    $align.Alignment=[Drawing.StringAlignment]::Center
    $g.DrawString('Rift',$font,[Drawing.Brushes]::White,[Drawing.PointF]::new(246,297),$align)
    $font.Dispose()
    $align.Dispose()
    $surface.Save((Join-Path $Stage 'Panel.png'),[Drawing.Imaging.ImageFormat]::Png)
} finally {
    $g.Dispose()
    $surface.Dispose()
    $logo.Dispose()
    $icon.Dispose()
}
