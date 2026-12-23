# Puts assets/vinyra.ico into an exe file, so Windows shows the logo on the file itself.
# Usage: powershell -ExecutionPolicy Bypass -File installer/set-icon.ps1 -Exe path\to\file.exe
param([Parameter(Mandatory)][string]$Exe)
$ErrorActionPreference = "Stop"
Add-Type -Namespace Vinyra -Name Resources -MemberDefinition @"
[DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
public static extern IntPtr BeginUpdateResource(string file, bool deleteExisting);
[DllImport("kernel32.dll", SetLastError = true)]
public static extern bool UpdateResource(IntPtr update, IntPtr type, IntPtr name, ushort language, byte[] data, uint size);
[DllImport("kernel32.dll", SetLastError = true)]
public static extern bool EndUpdateResource(IntPtr update, bool discard);
"@
$path = (Resolve-Path -LiteralPath $Exe).Path
$ico = [IO.File]::ReadAllBytes((Join-Path (Split-Path $PSScriptRoot -Parent) "assets/vinyra.ico"))
$count = [BitConverter]::ToUInt16($ico, 4)
function Set-ExeIcon {
    $update = [Vinyra.Resources]::BeginUpdateResource($path, $false)
    if ($update -eq [IntPtr]::Zero) { return $false }
    $ok = $true
    # The group lists every size like the ico file does, with an id instead of a file offset.
    $group = New-Object IO.MemoryStream
    $group.Write($ico, 0, 6)
    for ($i = 0; $i -lt $count; $i++) {
        $entry = 6 + 16 * $i
        $size = [BitConverter]::ToUInt32($ico, $entry + 8)
        $image = New-Object byte[] $size
        [Array]::Copy($ico, [BitConverter]::ToUInt32($ico, $entry + 12), $image, 0, $size)
        $ok = [Vinyra.Resources]::UpdateResource($update, [IntPtr]3, [IntPtr]($i + 1), 1033, $image, $size) -and $ok
        $group.Write($ico, $entry, 12)
        $group.Write([BitConverter]::GetBytes([uint16]($i + 1)), 0, 2)
    }
    $ok = [Vinyra.Resources]::UpdateResource($update, [IntPtr]14, [IntPtr]1, 1033, $group.ToArray(), $group.Length) -and $ok
    [Vinyra.Resources]::EndUpdateResource($update, !$ok) -and $ok
}
# A virus scanner can hold a new exe for a moment.
for ($try = 1; !(Set-ExeIcon); $try++) {
    if ($try -eq 20) { throw "Could not set the icon of $path" }
    Start-Sleep -Milliseconds 500
}
