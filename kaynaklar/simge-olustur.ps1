# Vinyra simgesini uretir: koyu zemin uzerinde, isiltili bir plak ve sicak tonlu etiketi.
# Her boyut 1024 px'de cizilip yumusakca kucultulur (kenarlar temiz kalsin diye).
# Cikti: vinyra.ico (16-256 px), simge-64.rgba (pencere simgesi, ham RGBA), simge-onizleme.png
# Kullanim:  powershell -ExecutionPolicy Bypass -File kaynaklar\simge-olustur.ps1
Add-Type -AssemblyName System.Drawing
$klasor = $PSScriptRoot

function Renk([int]$a, [int]$r, [int]$g, [int]$b) { [System.Drawing.Color]::FromArgb($a, $r, $g, $b) }
function Firca($renk) { New-Object System.Drawing.SolidBrush $renk }
function Kalem($renk, [single]$k) { New-Object System.Drawing.Pen $renk, $k }
function Daire($g, $firca, [single]$cx, [single]$cy, [single]$r) { $g.FillEllipse($firca, $cx - $r, $cy - $r, 2 * $r, 2 * $r) }
function Halka($g, $kalem, [single]$cx, [single]$cy, [single]$r) { $g.DrawEllipse($kalem, $cx - $r, $cy - $r, 2 * $r, 2 * $r) }
function Nokta([single]$x, [single]$y) { New-Object System.Drawing.PointF $x, $y }
function Egim($a, $b, $r1, $r2) { New-Object System.Drawing.Drawing2D.LinearGradientBrush $a, $b, $r1, $r2 }

function Yuvarlak-Kare([single]$x, [single]$y, [single]$w, [single]$r) {
    $p = New-Object System.Drawing.Drawing2D.GraphicsPath
    $p.AddArc($x, $y, 2 * $r, 2 * $r, 180, 90)
    $p.AddArc($x + $w - 2 * $r, $y, 2 * $r, 2 * $r, 270, 90)
    $p.AddArc($x + $w - 2 * $r, $y + $w - 2 * $r, 2 * $r, 2 * $r, 0, 90)
    $p.AddArc($x, $y + $w - 2 * $r, 2 * $r, 2 * $r, 90, 90)
    $p.CloseFigure(); $p
}

# Ana cizim (1024 x 1024)
function Buyuk-Simge {
    $N = 1024
    $bmp = New-Object System.Drawing.Bitmap $N, $N, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = 'AntiAlias'; $g.PixelOffsetMode = 'HighQuality'; $g.CompositingQuality = 'HighQuality'
    $g.Clear([System.Drawing.Color]::Transparent)

    # 1) Zemin: gece mavisinden siyaha
    $zemin = Yuvarlak-Kare 56 56 912 210
    $g.FillPath((Egim (Nokta 0 56) (Nokta 0 968) (Renk 255 34 30 64) (Renk 255 8 8 14)), $zemin)
    $g.SetClip($zemin)
    # ust kenarda ince isik
    $g.FillRectangle((Egim (Nokta 0 56) (Nokta 0 300) (Renk 16 255 255 255) (Renk 0 255 255 255)), 56, 56, 912, 244)
    # plagin arkasinda sicak bir hare
    $hare = New-Object System.Drawing.Drawing2D.GraphicsPath; $hare.AddEllipse(132, 168, 760, 760)
    $hb = New-Object System.Drawing.Drawing2D.PathGradientBrush $hare
    $hb.CenterColor = Renk 80 255 120 70; $hb.SurroundColors = [System.Drawing.Color[]]@((Renk 0 255 120 70))
    $g.FillPath($hb, $hare)
    $g.ResetClip()
    $g.DrawPath((Kalem (Renk 34 255 255 255) 4), $zemin)

    # 2) Plak
    $cx = 512; $cy = 528; $R = 336
    Daire $g (Firca (Renk 255 5 5 9)) $cx $cy ($R + 8)
    $plak = New-Object System.Drawing.Drawing2D.GraphicsPath; $plak.AddEllipse($cx - $R, $cy - $R, 2 * $R, 2 * $R)
    $pb = New-Object System.Drawing.Drawing2D.PathGradientBrush $plak
    $pb.CenterPoint = Nokta $cx $cy
    $pb.CenterColor = Renk 255 34 34 46; $pb.SurroundColors = [System.Drawing.Color[]]@((Renk 255 13 13 19))
    $g.FillPath($pb, $plak)
    foreach ($r in 318, 296, 276, 254, 232, 212, 190) { Halka $g (Kalem (Renk 24 255 255 255) 3) $cx $cy $r }
    # yansima: karsilikli iki isik dilimi
    $g.SetClip($plak)
    foreach ($bas in 215, 35) {
        $g.FillPie((Firca (Renk 30 255 255 255)), $cx - $R, $cy - $R, 2 * $R, 2 * $R, $bas, 34)
        $g.FillPie((Firca (Renk 30 255 255 255)), $cx - $R, $cy - $R, 2 * $R, 2 * $R, $bas + 9, 14)
    }
    $g.ResetClip()
    Halka $g (Kalem (Renk 46 255 255 255) 4) $cx $cy ($R - 2)

    # 3) Etiket: amber -> mercan
    $E = 136
    Daire $g (Firca (Renk 255 8 8 12)) $cx $cy ($E + 10)
    Daire $g (Egim (Nokta ($cx - $E) ($cy - $E)) (Nokta ($cx + $E) ($cy + $E)) (Renk 255 255 189 89) (Renk 255 238 70 98)) $cx $cy $E
    Halka $g (Kalem (Renk 70 90 20 30) 4) $cx $cy ($E - 34)
    $ep = New-Object System.Drawing.Drawing2D.GraphicsPath; $ep.AddEllipse($cx - $E, $cy - $E, 2 * $E, 2 * $E)
    $g.SetClip($ep)
    $g.FillEllipse((Firca (Renk 46 255 255 255)), $cx - $E - 60, $cy - $E - 150, 2 * $E, 2 * $E)
    $g.ResetClip()
    Daire $g (Firca (Renk 255 12 12 18)) $cx $cy 22   # mil deligi

    $g.Dispose(); $bmp
}

$buyuk = Buyuk-Simge
function Kucult([int]$n) {
    $b = New-Object System.Drawing.Bitmap $n, $n, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($b)
    $g.InterpolationMode = 'HighQualityBicubic'; $g.PixelOffsetMode = 'HighQuality'; $g.CompositingQuality = 'HighQuality'
    $g.Clear([System.Drawing.Color]::Transparent)
    $g.DrawImage($buyuk, 0, 0, $n, $n); $g.Dispose(); $b
}

# ICO: her boyut PNG olarak gomulur
$boyutlar = 16, 20, 24, 32, 40, 48, 64, 128, 256
$pngler = foreach ($n in $boyutlar) {
    $b = Kucult $n; $ms = New-Object System.IO.MemoryStream
    $b.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png); $b.Dispose()
    , $ms.ToArray()
}
$ico = New-Object System.IO.MemoryStream
$bw = New-Object System.IO.BinaryWriter $ico
$bw.Write([uint16]0); $bw.Write([uint16]1); $bw.Write([uint16]$boyutlar.Count)
$konum = 6 + 16 * $boyutlar.Count
for ($i = 0; $i -lt $boyutlar.Count; $i++) {
    $n = $boyutlar[$i]; $veri = $pngler[$i]; $k = if ($n -ge 256) { 0 } else { $n }
    $bw.Write([byte]$k); $bw.Write([byte]$k); $bw.Write([byte]0); $bw.Write([byte]0)
    $bw.Write([uint16]1); $bw.Write([uint16]32); $bw.Write([uint32]$veri.Length); $bw.Write([uint32]$konum)
    $konum += $veri.Length
}
foreach ($veri in $pngler) { $bw.Write($veri) }
[System.IO.File]::WriteAllBytes((Join-Path $klasor "vinyra.ico"), $ico.ToArray())

# Pencere simgesi: 64x64 ham RGBA
$b = Kucult 64
$rgba = New-Object byte[] (64 * 64 * 4)
for ($y = 0; $y -lt 64; $y++) { for ($x = 0; $x -lt 64; $x++) {
    $c = $b.GetPixel($x, $y); $i = ($y * 64 + $x) * 4
    $rgba[$i] = $c.R; $rgba[$i + 1] = $c.G; $rgba[$i + 2] = $c.B; $rgba[$i + 3] = $c.A
} }
[System.IO.File]::WriteAllBytes((Join-Path $klasor "simge-64.rgba"), $rgba); $b.Dispose()

# Arayuzde kullanilan 128 px PNG
$b = Kucult 128; $b.Save((Join-Path $klasor "vinyra-128.png"), [System.Drawing.Imaging.ImageFormat]::Png); $b.Dispose()

# Onizleme: acik ve koyu zeminde, buyuk ve kucuk boyutlar
$on = New-Object System.Drawing.Bitmap 760, 300
$g = [System.Drawing.Graphics]::FromImage($on)
$g.FillRectangle((Firca (Renk 255 242 242 247)), 0, 0, 380, 300)
$g.FillRectangle((Firca (Renk 255 28 28 30)), 380, 0, 380, 300)
foreach ($ox in 0, 380) {
    $g.DrawImage((Kucult 256), $ox + 12, 22)
    $y = 30; foreach ($n in 64, 32, 16) { $g.DrawImage((Kucult $n), $ox + 290, $y); $y += $n + 24 }
}
$g.Dispose(); $on.Save((Join-Path $klasor "simge-onizleme.png"), [System.Drawing.Imaging.ImageFormat]::Png)
"Simgeler uretildi."
