// Linux process-level oracle for graph worker backpressure.
package main

import (
 "bufio"
 "bytes"
 "context"
 "encoding/json"
 "fmt"
 "io"
 "os"
 "os/exec"
 "strings"
 "syscall"
 "time"
 "unsafe"
)

type Case struct { ID string; Worker string; Action string; Exit int }
type Corpus struct { Cases []Case; PayloadCharacters int; MinimumQueuedBytes int }
type Port struct { Argument string; Ready string }

func check(err error) { if err != nil { panic(err) } }
func read(path string, value any) { b,err:=os.ReadFile(path); check(err); check(json.Unmarshal(b,value)) }

func exercise(c Case, port Port, size, minimum int) {
 payload:=strings.Repeat("x",size)
 var request any=map[string]any{"data":payload}
 if c.Worker=="finite" {request=map[string]any{"version":1,"operation":"single-project","project":map[string]any{"name":"large","root":"pkg","targets":map[string]any{},"data":payload}}}
 raw,err:=json.Marshal(request);check(err)
 ctx,stop:=context.WithTimeout(context.Background(),15*time.Second);defer stop()
 cmd:=exec.CommandContext(ctx,"/repo",port.Argument)
 reader,writer,err:=os.Pipe();check(err);defer reader.Close()
 cmd.Stdout=writer;cmd.Stderr=os.Stderr
 stdin,err:=cmd.StdinPipe();check(err);check(cmd.Start());defer cmd.Process.Kill();check(writer.Close())
 out:=bufio.NewReader(reader)
 if port.Ready!="" { line,err:=out.ReadString('\n');check(err);if line!=port.Ready+"\n" {panic(line)} }
 go func(){_,_=io.Copy(stdin,bytes.NewReader(raw));_=stdin.Close()}()
 var queued int32
 until:=time.Now().Add(8*time.Second)
 for {
  _,_,err:=syscall.Syscall(syscall.SYS_IOCTL,reader.Fd(),syscall.TIOCINQ,uintptr(unsafe.Pointer(&queued)));if err!=0{panic(err)}
  if int(queued)>=minimum{break};if time.Now().After(until){panic("pipe never filled")};time.Sleep(10*time.Millisecond)
 }
 time.Sleep(150*time.Millisecond)
 start:=time.Now()
 if c.Action=="interrupt"{check(cmd.Process.Signal(syscall.SIGINT))}else{
  b,err:=io.ReadAll(out);check(err)
  if c.Worker=="finite"{var r struct{Document string};check(json.Unmarshal(b,&r));b=[]byte(r.Document)}
  var row struct{Data string};check(json.Unmarshal(b,&row));if row.Data!=payload{panic("payload mismatch")}
 }
 _=cmd.Wait()
 if cmd.ProcessState.ExitCode()!=c.Exit || (c.Action=="interrupt" && time.Since(start)>time.Second){panic(c.ID+" unexpected exit "+cmd.ProcessState.String())}
 fmt.Printf("PASS %s queued=%d status=%d elapsed=%v\n",c.ID,queued,c.Exit,time.Since(start))
}

func main(){
 var corpus Corpus;read("/cases.json",&corpus);var ports map[string]Port;read("/ports.json",&ports)
 for _,c:=range corpus.Cases{if port,ok:=ports[c.Worker];ok{exercise(c,port,corpus.PayloadCharacters,corpus.MinimumQueuedBytes)}}
 fmt.Println("SEMIO_LINUX_GRAPH_OUTPUT_PASS")
}
