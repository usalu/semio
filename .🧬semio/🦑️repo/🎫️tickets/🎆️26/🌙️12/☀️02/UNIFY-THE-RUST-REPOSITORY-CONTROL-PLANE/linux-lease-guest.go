// 🐧 Executes the actual bundled lease fixture as a Linux guest init.
package main
import("fmt";"os";"os/exec";"syscall")
func main(){
 syscall.Mount("proc","/proc","proc",0,"")
 os.MkdirAll("/work/🗑️generated",0700)
 cmd:=exec.Command("/usr/bin/bun","/lease-interop.js")
 cmd.Dir="/work"
 cmd.Env=append(os.Environ(),"HOME=/tmp","TMPDIR=/tmp","SEMIO_LANGUAGE=en")
 data,err:=cmd.CombinedOutput()
 fmt.Print(string(data))
 if err==nil{fmt.Println("SEMIO_LINUX_LEASE_INTEROP_PASS")}else{fmt.Printf("SEMIO_LINUX_LEASE_INTEROP_FAIL %v\n",err)}
 syscall.Sync();syscall.Reboot(syscall.LINUX_REBOOT_CMD_POWER_OFF)
}
