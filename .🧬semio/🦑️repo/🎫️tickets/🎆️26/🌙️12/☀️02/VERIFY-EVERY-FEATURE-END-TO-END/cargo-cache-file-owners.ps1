param([Parameter(Mandatory)][string[]] $Paths)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class CargoCacheOwners {
  [StructLayout(LayoutKind.Sequential)] public struct ProcessKey { public int Id; public System.Runtime.InteropServices.ComTypes.FILETIME Started; }
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] public struct ProcessInfo {
    public ProcessKey Process;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 256)] public string Name;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 64)] public string Service;
    public uint Type, Status, Session;
    [MarshalAs(UnmanagedType.Bool)] public bool Restartable;
  }
  [DllImport("rstrtmgr.dll", CharSet = CharSet.Unicode)] public static extern int RmStartSession(out uint session, int flags, StringBuilder key);
  [DllImport("rstrtmgr.dll", CharSet = CharSet.Unicode)] public static extern int RmRegisterResources(uint session, uint pathCount, string[] paths, uint processCount, IntPtr processes, uint serviceCount, IntPtr services);
  [DllImport("rstrtmgr.dll")] public static extern int RmGetList(uint session, out uint needed, ref uint provided, [In, Out] ProcessInfo[] owners, ref uint reason);
  [DllImport("rstrtmgr.dll")] public static extern int RmEndSession(uint session);
}
'@
foreach ($path in $Paths) {
    $file = (Resolve-Path -LiteralPath $path).Path
    [uint32]$session = 0
    $status = [CargoCacheOwners]::RmStartSession([ref]$session, 0, [Text.StringBuilder]::new(33))
    if ($status -ne 0) { throw "RmStartSession returned $status" }
    try {
        $status = [CargoCacheOwners]::RmRegisterResources($session, 1, @($file), 0, [IntPtr]::Zero, 0, [IntPtr]::Zero)
        if ($status -ne 0) { throw "RmRegisterResources returned $status" }
        [uint32]$needed = 0; [uint32]$provided = 0; [uint32]$reason = 0
        $status = [CargoCacheOwners]::RmGetList($session, [ref]$needed, [ref]$provided, $null, [ref]$reason)
        $owners = @()
        if ($status -eq 234) {
            $provided = $needed
            $entries = New-Object 'CargoCacheOwners+ProcessInfo[]' $provided
            $status = [CargoCacheOwners]::RmGetList($session, [ref]$needed, [ref]$provided, $entries, [ref]$reason)
            if ($status -eq 0) { $owners = @($entries | Select-Object -First $provided | ForEach-Object { @{ id = $_.Process.Id; name = $_.Name } }) }
        }
        if ($status -ne 0) { throw "RmGetList returned $status" }
        @{ path = $file; owners = $owners } | ConvertTo-Json -Compress
    } finally { [void][CargoCacheOwners]::RmEndSession($session) }
}
