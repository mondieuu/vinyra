# Vinyra simgesini uretir: mercan renkli bir album kapagi ve icinden cikan plak.
# Her boyut 1024 px'de cizilip yumusakca kucultulur (kenarlar temiz kalsin diye).
# Cikti: vinyra.ico (16-256 px), icon-64.rgba (pencere simgesi, ham RGBA), icon-preview.png
# Kullanim:  powershell -ExecutionPolicy Bypass -File assets\generate-icon.ps1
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

# Kalinligi degisen firca izi: $q bir Bezier egrisinin dort noktasi, $r0-$r2 yaricaplar
function Iz($g, $firca, $q, $r0, $r1, $r2, $kay) {
    for ($i = 0; $i -le 500; $i++) {
        $t = $i / 500; $u = 1 - $t
        $x = $u*$u*$u*$q[0] + 3*$u*$u*$t*$q[2] + 3*$u*$t*$t*$q[4] + $t*$t*$t*$q[6]
        $y = $u*$u*$u*$q[1] + 3*$u*$u*$t*$q[3] + 3*$u*$t*$t*$q[5] + $t*$t*$t*$q[7]
        Daire $g $firca ($x + $kay) ($y + $kay) ($u*$u*$r0 + 2*$u*$t*$r1 + $t*$t*$r2)
    }
}

# Ana cizim (1024 x 1024): uygulamadaki album kartlari gibi, kapagindan cikan bir plak
function Buyuk-Simge {
    $N = 1024
    $bmp = New-Object System.Drawing.Bitmap $N, $N, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = 'AntiAlias'; $g.PixelOffsetMode = 'HighQuality'; $g.CompositingQuality = 'HighQuality'
    $g.Clear([System.Drawing.Color]::Transparent)

    # 1) Plak
    $cx = 672; $cy = 512; $R = 342
    $plak = New-Object System.Drawing.Drawing2D.GraphicsPath; $plak.AddEllipse($cx - $R, $cy - $R, 2 * $R, 2 * $R)
    Daire $g (Firca (Renk 255 62 54 51)) $cx $cy $R
    for ($r = 326; $r -gt 165; $r -= 19) { Halka $g (Kalem (Renk 42 255 255 255) 4) $cx $cy $r }
    foreach ($r in 294, 246, 198) { Halka $g (Kalem (Renk 150 11 9 9) 7) $cx $cy $r }
    # yansima: kenarlari yumusak, karsilikli iki isik dilimi
    $g.SetClip($plak)
    foreach ($orta in 322, 142) {
        for ($i = 1; $i -le 12; $i++) {
            $g.FillPie((Firca (Renk 7 255 255 255)), $cx - $R, $cy - $R, 2 * $R, 2 * $R, $orta - 2.4 * $i, 4.8 * $i)
        }
    }
    $g.ResetClip()
    # koyu gorev cubugunda da secilsin diye acik kenar
    Halka $g (Kalem (Renk 190 255 226 216) 14) $cx $cy ($R - 7)
    # etiket
    Daire $g (Egim (Nokta 540 380) (Nokta 810 650) (Renk 255 255 190 172) (Renk 255 238 127 106)) $cx $cy 156
    Halka $g (Kalem (Renk 64 39 21 19) 5) $cx $cy 130

    # 2) Kapagin plaga dusen golgesi
    $x = 12; $y = 148; $S = 728
    $g.SetClip($plak)
    for ($i = 1; $i -le 10; $i++) { $g.FillPath((Firca (Renk 20 0 0 0)), (Yuvarlak-Kare ($x + 4 * $i) $y $S 64)) }
    $g.ResetClip()

    # 3) Kapak: uygulamanin mercan rengi
    $kapak = Yuvarlak-Kare $x $y $S 64
    $g.FillPath((Egim (Nokta $x $y) (Nokta ($x + $S) ($y + $S)) (Renk 255 255 184 164) (Renk 255 232 108 88)), $kapak)
    $g.DrawPath((Kalem (Renk 60 255 255 255) 5), (Yuvarlak-Kare ($x + 3) ($y + 3) ($S - 6) 61))

    # 4) V harfi: 50'lerin tabela yazisi gibi, koyu golgeli krem bir firca izi
    $koyu = Firca (Renk 255 39 21 19); $krem = Firca (Renk 255 255 236 214)
    foreach ($kay in 26, 22, 18, 14, 10, 5, 0) {
        $firca = if ($kay) { $koyu } else { $krem }
        $ek = if ($kay) { 10 } else { 0 }   # golge ayni zamanda ince bir kenar cizgisi
        Iz $g $firca @(140, 470, 108, 340, 216, 272, 272, 362) (20 + $ek) (28 + $ek) (52 + $ek) $kay
        Iz $g $firca @(272, 362, 322, 450, 326, 590, 346, 700) (52 + $ek) (70 + $ek) (40 + $ek) $kay
        Iz $g $firca @(346, 700, 446, 630, 534, 490, 534, 366) (40 + $ek) (24 + $ek) (28 + $ek) $kay
        Iz $g $firca @(534, 366, 534, 276, 628, 290, 632, 376) (28 + $ek) (34 + $ek) (16 + $ek) $kay
    }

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
[System.IO.File]::WriteAllBytes((Join-Path $klasor "icon-64.rgba"), $rgba); $b.Dispose()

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
$g.Dispose(); $on.Save((Join-Path $klasor "icon-preview.png"), [System.Drawing.Imaging.ImageFormat]::Png)
"Simgeler uretildi."
