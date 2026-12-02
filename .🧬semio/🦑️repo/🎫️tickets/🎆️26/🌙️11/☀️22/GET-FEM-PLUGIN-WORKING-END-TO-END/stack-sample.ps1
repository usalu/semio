param([int]$ProcessId,[string]$Pdb)
Add-Type -TypeDefinition @"
using System;using System.Runtime.InteropServices;using System.Text;
public static class Sampler{
 [DllImport("kernel32.dll")]public static extern IntPtr OpenProcess(uint a,bool i,uint p);
 [DllImport("kernel32.dll")]public static extern IntPtr OpenThread(uint a,bool i,uint t);
 [DllImport("kernel32.dll")]public static extern uint SuspendThread(IntPtr h);
 [DllImport("kernel32.dll")]public static extern int ResumeThread(IntPtr h);
 [DllImport("kernel32.dll")]public static extern bool GetThreadContext(IntPtr h,IntPtr ctx);
 [DllImport("kernel32.dll")]public static extern bool ReadProcessMemory(IntPtr p,IntPtr a,byte[] b,int n,out IntPtr r);
 [DllImport("dbghelp.dll",CharSet=CharSet.Ansi)]public static extern bool SymInitialize(IntPtr p,string path,bool inv);
 [DllImport("dbghelp.dll")]public static extern bool SymFromAddr(IntPtr p,ulong a,out ulong d,IntPtr sym);
 [DllImport("dbghelp.dll")]public static extern ulong SymLoadModuleEx(IntPtr p,IntPtr f,string img,string mod,ulong b,uint s,IntPtr d,uint fl);
 [DllImport("dbghelp.dll")]public static extern uint SymSetOptions(uint o);
}
"@
$p=Get-Process -Id $ProcessId
$h=[Sampler]::OpenProcess(0x1F0FFF,$false,[uint32]$ProcessId)
[void][Sampler]::SymSetOptions(18)
[void][Sampler]::SymInitialize($h,[IO.Path]::GetDirectoryName($p.MainModule.FileName),$false)
$mod=$p.MainModule
$ld=[Sampler]::SymLoadModuleEx($h,[IntPtr]::Zero,$mod.FileName,$null,[uint64]$mod.BaseAddress.ToInt64(),[uint32]$mod.ModuleMemorySize,[IntPtr]::Zero,0)
"load=$ld file=$($mod.FileName)";$base=$mod.BaseAddress.ToInt64();$end=$base+$mod.ModuleMemorySize
$sym=[Runtime.InteropServices.Marshal]::AllocHGlobal(2048)
function Name($a){[Runtime.InteropServices.Marshal]::WriteInt32($sym,0,88);[Runtime.InteropServices.Marshal]::WriteInt32($sym,4,0);[Runtime.InteropServices.Marshal]::WriteInt32($sym,80,1000);$d=[uint64]0;if([Sampler]::SymFromAddr($h,[uint64]$a,[ref]$d,$sym)){[Runtime.InteropServices.Marshal]::PtrToStringAnsi([IntPtr]($sym.ToInt64()+84))}else{'?'}}
$ctx=[Runtime.InteropServices.Marshal]::AllocHGlobal(1232+16)
foreach($t in $p.Threads){
 $th=[Sampler]::OpenThread(0x1F03FF,$false,[uint32]$t.Id)
 if($th -eq [IntPtr]::Zero){continue}
 [void][Sampler]::SuspendThread($th)
 $al=($ctx.ToInt64()+15) -band (-bnot 15L);$c=[IntPtr]$al
 for($i=0;$i -lt 1232;$i++){[Runtime.InteropServices.Marshal]::WriteByte($c,$i,0)}
 [Runtime.InteropServices.Marshal]::WriteInt32($c,0x30,0x10000F)
 if([Sampler]::GetThreadContext($th,$c)){
  $rsp=[Runtime.InteropServices.Marshal]::ReadInt64($c,0x98);$rip=[Runtime.InteropServices.Marshal]::ReadInt64($c,0xF8)
  "THREAD $($t.Id) rip=$(Name $rip)"
  $buf=New-Object byte[] 262144;$r=[IntPtr]::Zero
  if([Sampler]::ReadProcessMemory($h,[IntPtr]$rsp,$buf,$buf.Length,[ref]$r)){
   $seen=0
   for($o=0;$o -lt $r.ToInt64()-8 -and $seen -lt 60;$o+=8){$v=[BitConverter]::ToInt64($buf,$o);if($v -ge $base -and $v -lt $end){"  rva=0x{0:X} {1}" -f ($v-$base),(Name $v);$seen++}}
  }
 }
 [void][Sampler]::ResumeThread($th)
}
