// 🐧 Executes public Linux entry points in a disposable, disconnected VM.
package main

import (
 "bufio"
 "bytes"
 "context"
 "crypto/sha256"
 "encoding/json"
 "fmt"
 "io"
 "net/url"
 "os"
 "os/exec"
 "path/filepath"
 "runtime"
 "reflect"
 "sort"
 "strings"
 "syscall"
 "time"
 "unsafe"
)

func check(err error) {
 if err != nil { panic(err) }
}

func command(args ...string) []byte {
 cmd := exec.Command("/repo", args...)
 cmd.Env = append(os.Environ(), "SEMIO_LANGUAGE=en")
 data, err := cmd.CombinedOutput()
 if err != nil { panic(fmt.Sprintf("%v: %s: %v",args,data,err)) }
 return data
}

func verifyStageDiscovery(page map[string]any, next func(string, int) map[string]any) {
 expected := map[string][]string{"stage_lock":{"stage"}, "stage_cargo":{"stage","args"}}
 names := map[string]bool{}
 cursors := map[string]bool{}
 for id:=3; id<19; id++ {
  for _,item:=range page["tools"].([]any) {
   tool:=item.(map[string]any)
   name:=tool["name"].(string)
   if names[name] {panic("Repeated MCP tool across pages: "+name)}
   names[name]=true
   fields,required:=expected[name]
   if !required {continue}
   schema:=tool["inputSchema"].(map[string]any)
   if schema["type"]!="object" || schema["additionalProperties"]!=false {panic("Open stage tool argument schema: "+name)}
   declared:=map[string]bool{}
   for _,value:=range schema["required"].([]any) {declared[value.(string)]=true}
   if len(declared)!=len(fields) {panic("Unexpected stage tool arguments: "+name)}
   for _,field:=range fields {if !declared[field] {panic("Missing required stage tool argument: "+name+" "+field)}}
   delete(expected,name)
  }
  if raw,exists:=page["nextCursor"]; !exists || raw==nil {
   if len(expected)!=0 {panic(fmt.Sprintf("Missing declared MCP stage tools: %v",expected))}
   fmt.Println("SEMIO_LINUX_MCP_STAGE_PASS stage_lock stage_cargo")
   return
  }
  cursor:=page["nextCursor"].(string)
  if cursor=="" || cursors[cursor] {panic("Invalid MCP tool cursor")}
  cursors[cursor]=true
  page=next(cursor,id)
 }
 panic("MCP tool catalogue exceeded the test page bound")
}

func verifyGlobalOptions(data []byte) {
 var corpus struct {
  Arguments [][]string `json:"arguments"`
  InvalidArguments [][]string `json:"invalidArguments"`
  Capabilities []string `json:"capabilities"`
 }
 check(json.Unmarshal(data,&corpus))
 if len(corpus.Arguments)==0 || len(corpus.InvalidArguments)==0 || len(corpus.Capabilities)==0 {panic("incomplete MCP global options corpus")}
 root:="/work/portable checkout é"
 check(os.MkdirAll(filepath.Join(root,".🧬semio/🦑️repo"),0755))
 check(os.WriteFile(filepath.Join(root,"package.json"),[]byte(`{"workspaces":[]}`),0644))
 check(os.WriteFile(filepath.Join(root,"📋️project.json"),[]byte(`{}`),0644))
 const wire=`{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"linux-mcp-global-options","version":"1"}}}`+"\n"
 run:=func(vector []string) ([]byte,string,error) {
  args:=make([]string,len(vector))
  for i,word:=range vector {args[i]=strings.ReplaceAll(word,"{root}",root)}
  ctx,cancel:=context.WithTimeout(context.Background(),15*time.Second)
  defer cancel()
  cmd:=exec.CommandContext(ctx,"/repo",args...)
  cmd.Dir=root
  cmd.Env=append(os.Environ(),"SEMIO_LANGUAGE=en")
  cmd.Stdin=strings.NewReader(wire)
  var stderr bytes.Buffer
  cmd.Stderr=&stderr
  stdout,err:=cmd.Output()
  check(ctx.Err())
  return stdout,stderr.String(),err
 }
 for _,vector:=range corpus.Arguments {
  stdout,stderr,err:=run(vector)
  if err!=nil {panic(fmt.Sprintf("MCP globals %q: %v: %s",vector,err,stderr))}
  var initialized bool
  for _,line:=range bytes.Split(bytes.TrimSpace(stdout),[]byte("\n")) {
   var reply struct {
    ID json.RawMessage `json:"id"`
    Result struct {Capabilities map[string]json.RawMessage `json:"capabilities"`} `json:"result"`
   }
   check(json.Unmarshal(line,&reply))
   if string(reply.ID)!="1" {continue}
   if initialized {panic("duplicate MCP initialize response")}
   initialized=true
   for _,name:=range corpus.Capabilities {
    if raw,ok:=reply.Result.Capabilities[name];!ok || bytes.Equal(raw,[]byte("null")) {panic(fmt.Sprintf("MCP globals %q missing %s",vector,name))}
   }
  }
  if !initialized {panic(fmt.Sprintf("MCP globals %q missing initialize response",vector))}
 }
 for _,vector:=range corpus.InvalidArguments {
  stdout,stderr,err:=run(vector)
  expect:="Unknown language"
  for _,word:=range vector {if word=="--repo" {expect="--repo"}}
  exit,ok:=err.(*exec.ExitError)
  if !ok || exit.ExitCode()<=0 || len(stdout)!=0 || !strings.Contains(stderr,expect) {panic(fmt.Sprintf("MCP globals accepted invalid %q: %v %q %q",vector,err,stdout,stderr))}
 }
 fmt.Printf("SEMIO_LINUX_MCP_GLOBAL_OPTIONS_PASS accepted=%d refused=%d capabilities=%s\n",len(corpus.Arguments),len(corpus.InvalidArguments),strings.Join(corpus.Capabilities,","))
}

func verifyClientRoots(binary,base string) {
 marker:=filepath.Join(base,"one space é")
 other:=filepath.Join(base,"other")
 for path,file:=range map[string]string{marker:"affirmed.rs",other:"ungranted.rs"} {
  check(os.MkdirAll(filepath.Join(path,"code"),0755))
  check(os.WriteFile(filepath.Join(path,"package.json"),[]byte(`{"workspaces":[]}`),0644))
  check(os.WriteFile(filepath.Join(path,"📋️project.json"),[]byte(`{}`),0644))
  check(os.WriteFile(filepath.Join(path,"code",file),[]byte("pub fn owned() {}\n"),0644))
 }
 ctx,cancel:=context.WithTimeout(context.Background(),15*time.Second)
 defer cancel()
 cmd:=exec.CommandContext(ctx,binary,"--json","mcp","codex")
 cmd.WaitDelay=time.Second
 cmd.Dir="/"
 for _,value:=range os.Environ(){
  key,_,_:=strings.Cut(value,"=")
  if key!="SEMIO_WORKSPACE_ROOT" && key!="REPO_ROOT" && key!="SEMIO_LANGUAGE" {cmd.Env=append(cmd.Env,value)}
 }
 cmd.Env=append(cmd.Env,"SEMIO_LANGUAGE=en")
 input,err:=cmd.StdinPipe();check(err)
 output,err:=cmd.StdoutPipe();check(err)
 var stderr bytes.Buffer
 cmd.Stderr=&stderr
 check(cmd.Start())
 defer cmd.Process.Kill()
 writer,reader:=json.NewEncoder(input),json.NewDecoder(output)
 send:=func(fields map[string]any){fields["jsonrpc"]="2.0";check(writer.Encode(fields))}
 read:=func()map[string]any {
  var response map[string]any
  if err:=reader.Decode(&response);err!=nil { _=cmd.Wait();panic(fmt.Sprintf("MCP roots: %v: %s",err,stderr.String())) }
  return response
 }
 notify:=func(method string){send(map[string]any{"method":method})}
 send(map[string]any{"id":1,"method":"initialize","params":map[string]any{
  "protocolVersion":"2025-11-25","capabilities":map[string]any{"roots":map[string]bool{"listChanged":true}},
  "clientInfo":map[string]string{"name":"linux-mcp-roots","version":"1"},
 }})
 result:=read()
 if result["id"]!=float64(1) || result["result"]==nil {panic(fmt.Sprintf("MCP roots initialization: %v",result))}
 notify("notifications/initialized")
 disclose:=func(path string) {
  request:=read()
  if request["method"]!="roots/list" || request["id"]==nil {panic(fmt.Sprintf("MCP roots request: %v",request))}
  uri:=(&url.URL{Scheme:"file",Path:path}).String()
  send(map[string]any{"id":request["id"],"result":map[string]any{"roots":[]map[string]string{{"uri":uri}}}})
 }
 files:=func(id int,authorized bool){
  send(map[string]any{"id":id,"method":"resources/read","params":map[string]string{"uri":"repo://files/page?directory=code&limit=5"}})
  reply:=read()
  if reply["id"]!=float64(id) {panic(fmt.Sprintf("MCP roots reply: %v",reply))}
  if !authorized {
   detail,ok:=reply["error"].(map[string]any)
   if !ok || !strings.Contains(fmt.Sprint(detail["message"]),"root changed") {panic(fmt.Sprintf("MCP roots accepted a changed root: %v",reply))}
   return
  }
  if reply["error"]!=nil {panic(fmt.Sprintf("MCP roots scope refused authorized files: %v",reply))}
  contents:=reply["result"].(map[string]any)["contents"].([]any)
  var data struct {Items []struct{Path string `json:"path"`} `json:"items"`}
  check(json.Unmarshal([]byte(contents[0].(map[string]any)["text"].(string)),&data))
  if len(data.Items)!=1 || data.Items[0].Path!="code/affirmed.rs" {panic(fmt.Sprintf("MCP roots wrong file scope: %+v",data))}
 }
 disclose(marker);files(2,true)
 notify("notifications/roots/list_changed");disclose(other);files(3,false)
 notify("notifications/roots/list_changed");disclose(marker);files(4,true)
 check(input.Close());check(cmd.Wait())
 fmt.Println("SEMIO_LINUX_MCP_JSON_ROOTS_PASS disclosed refused-changed reconfirmed")
}

func verifyObserver() {
 check(os.MkdirAll("/observer/🗑️generated",0700))
 ctx,cancel:=context.WithTimeout(context.Background(),55*time.Second)
 defer cancel()
 cmd:=exec.CommandContext(ctx,"/usr/bin/bun","/observer/verify-mcp-activity-headless.ts","/repo")
 cmd.WaitDelay=time.Second
 cmd.Dir="/observer"
 data,err:=cmd.CombinedOutput()
 fmt.Print(string(data));check(err)
 fmt.Println("SEMIO_LINUX_MCP_OBSERVER_PASS")
}

func verifyFleetOutputActor() {
 const driver="/integrated-release/fleet-output.mjs"
 if _,err:=os.Stat(driver);os.IsNotExist(err){return}else{check(err)}
 ctx,cancel:=context.WithTimeout(context.Background(),12*time.Second)
 defer cancel()
 cmd:=exec.CommandContext(ctx,"/usr/bin/bun",driver,"/repo","/integrated-release/fleet-output-vectors.json","/integrated-release/fleet-output-wire.json")
 cmd.WaitDelay=time.Second
 data,err:=cmd.CombinedOutput()
 fmt.Print(string(data));check(err)
}

func integratedCommand(args ...string) ([]byte, []byte) {
 ctx,cancel:=context.WithTimeout(context.Background(),20*time.Second)
 defer cancel()
 cmd:=exec.CommandContext(ctx,"/repo",args...)
 cmd.WaitDelay=time.Second
 cmd.Dir="/work"
 cmd.Env=append(os.Environ(),"SEMIO_LANGUAGE=en","SEMIO_REPO_PROFILE=json")
 var stderr bytes.Buffer
 cmd.Stderr=&stderr
 output,err:=cmd.Output()
 if err!=nil {panic(fmt.Sprintf("public %q: %v: %s %s",args,err,output,stderr.Bytes()))}
 return output,stderr.Bytes()
}

func verifyGraphRequests() {
 fixture,err:=os.ReadFile("/integrated-release/native-graph-route-expectations.json")
 if os.IsNotExist(err) {return}
 check(err)
 var expected map[string][]string
 check(json.Unmarshal(fixture,&expected))
 output,_:=integratedCommand("--lang=en","doctor","--build-routes","--json")
 var report struct {Operations []struct {
  Operation string
  NativeGraphRequests []string
 }}
 check(json.Unmarshal(output,&report))
 if len(expected)==0 || len(report.Operations)!=len(expected) {panic("incomplete public graph route roster")}
 seen:=map[string]bool{}
 selected:=0
 for _,row:=range report.Operations {
  requests,found:=expected[row.Operation]
  if !found || seen[row.Operation] || !reflect.DeepEqual(requests,row.NativeGraphRequests) {
   panic(fmt.Sprintf("wrong public graph requests for %q: %v",row.Operation,row.NativeGraphRequests))
  }
  seen[row.Operation]=true
  if len(requests)>0 {selected++}
 }
 fmt.Printf("SEMIO_LINUX_NATIVE_GRAPH_REQUESTS_PASS operations=%d selected=%d\n",len(seen),selected)
}

func profileIncludes(stderr []byte, name string) bool {
 for _,line:=range bytes.Split(stderr,[]byte("\n")) {
  var record struct { Version int; Unit string; Rows []struct{Phase string} }
  if json.Unmarshal(line,&record)!=nil || record.Version!=1 || record.Unit!="ms" {continue}
  for _,row:=range record.Rows { if row.Phase==name {return true} }
 }
 return false
}

func verifyIntegratedStages() {
 var expected struct {Messages map[string]map[string]string}
 messages,err:=os.ReadFile("/integrated-release/stage-texts.json");check(err)
 check(json.Unmarshal(messages,&expected))
 stage:="/work/staged documentation é"
 check(os.MkdirAll(filepath.Join(stage,"tree"),0755))
 documents:=map[string]string{"stage.json":`{"version":1,"id":"linux-stage","lane":"evidence","title":"No Cargo change","bases":{},"deletes":[]}`,"tree/guide.md":"Staged documentation.\n"}
 for file,value:=range documents {check(os.WriteFile(filepath.Join(stage,file),[]byte(value),0644))}
 for _,language:=range []string{"en","de"} {
  output,stderr:=integratedCommand("--repo","/work","--lang="+language,"stage","lock",stage,"--json")
  var result struct {Status,Overlay string; Lines []string}
  check(json.Unmarshal(output,&result))
  if result.Status!="passed" || result.Overlay!="" || len(result.Lines)!=1 || result.Lines[0]!=expected.Messages["none.lock"][language] {panic(fmt.Sprintf("Stage no-Cargo result: %s",output))}
  if !profileIncludes(stderr,"stage.lock.native") || profileIncludes(stderr,"stage.lock.cargo") || profileIncludes(stderr,"door.runtime") {panic(fmt.Sprintf("Stage native path: %s",stderr))}
  for file,value:=range documents {actual,err:=os.ReadFile(filepath.Join(stage,file));check(err);if string(actual)!=value{panic("Stage changed an original fixture")}}
 }
 fmt.Println("SEMIO_LINUX_NATIVE_STAGE_LOCK_PASS en de")
}

func verifyIntegratedBench() {
 output,_:=integratedCommand("bench","latency","--commands=mcp-init","--runs=3","--json","--strict")
 var report struct {Results []struct{
  Command,Mode,Status string
  Samples []struct {Exit int; Observation struct {ProfilePhase struct {Name string; DurationMs float64}}}
  Verdict struct {Status string; Rows []struct {Metric string; Value,Budget float64}}
 }}
 check(json.Unmarshal(output,&report))
 if len(report.Results)!=1 {panic(string(output))}
 row:=report.Results[0]
 if row.Command!="mcp-init" || row.Mode!="dry-run" || row.Status!="ran" || row.Verdict.Status!="ok" || len(row.Samples)!=3 || len(row.Verdict.Rows)!=2 {panic(string(output))}
 for _,sample:=range row.Samples {
  phase:=sample.Observation.ProfilePhase
  if sample.Exit!=0||phase.Name!="mcp.workspace.initialize"||phase.DurationMs<=0 {panic(string(output))}
 }
 fmt.Printf("SEMIO_LINUX_NATIVE_MCP_BENCH_PASS wallMs=%.1f initializationMs=%.1f\n",row.Verdict.Rows[0].Value,row.Verdict.Rows[1].Value)
}

func verifyIntegratedCache() {
 store:="/work/cache-proof/v1/main/nx"
 check(os.MkdirAll(store+"/ab",0755))
 check(os.WriteFile(store+"/ab/abcdef",[]byte("hello"),0644))
 check(os.WriteFile(store+"/wrong-depth",[]byte("not a cache entry"),0644))
 output,stderr:=integratedCommand("remote-cache","status","--directory=/work/cache-proof","--text")
 var result struct {Remote json.RawMessage; Store struct {Entries,Bytes int}}
 check(json.Unmarshal(output,&result))
 if string(result.Remote)!="null" || result.Store.Entries!=1 || result.Store.Bytes!=5 || !profileIncludes(stderr,"remote-cache.local-only") {panic(fmt.Sprintf("Native cache report: %s %s",output,stderr))}
 fmt.Println("SEMIO_LINUX_NATIVE_CACHE_LOCAL_PASS entries=1 bytes=5")
}

func verifyIntegratedPlacement() {
 var fixture []struct {ID string;Request,Result json.RawMessage}
 body,err:=os.ReadFile("/integrated-release/placement-cases.json");check(err)
 check(json.Unmarshal(body,&fixture))
 for _,row:=range fixture {
  ctx,cancel:=context.WithTimeout(context.Background(),3*time.Second)
  cmd:=exec.CommandContext(ctx,"/repo","--resolve-fleet-placement-v1")
  cmd.Stdin=bytes.NewReader(row.Request)
  data,err:=cmd.Output();cancel()
  if string(row.Result)=="null" {
   exit,ok:=err.(*exec.ExitError)
   if !ok||exit.ExitCode()!=2||len(data)!=0 {panic(fmt.Sprintf("Placement accepted %s: %v %q",row.ID,err,data))}
   continue
  }
  check(err)
  var expected,actual any
  check(json.Unmarshal(row.Result,&expected));check(json.Unmarshal(data,&actual))
  if !reflect.DeepEqual(actual,expected) {panic(fmt.Sprintf("Placement %s: %s != %s",row.ID,data,row.Result))}
 }
 fmt.Printf("SEMIO_LINUX_NATIVE_FLEET_PLACEMENT_PASS vectors=%d\n",len(fixture))
}

func renameOracle() {
 var cases []struct{Operation,Source string; Destination,Error *string; After []*string}
 data,err:=os.ReadFile("/rename-cases.json");check(err)
 check(json.Unmarshal(data,&cases))
 check(os.Mkdir("/work/rename",0700))
 d,err:=os.Open("/work/rename");check(err);defer d.Close()
 for _,row:=range cases {
  paths:=[]string{"/work/rename/from","/work/rename/to"}
  check(os.WriteFile(paths[0],[]byte(row.Source),0600))
  if row.Destination!=nil {check(os.WriteFile(paths[1],[]byte(*row.Destination),0600))}
  from,_:=syscall.BytePtrFromString("from");to,_:=syscall.BytePtrFromString("to")
  flags:=uintptr(1);if row.Operation=="exchange"{flags=2}
  _,_,e:=syscall.Syscall6(syscall.SYS_RENAMEAT2,d.Fd(),uintptr(unsafe.Pointer(from)),d.Fd(),uintptr(unsafe.Pointer(to)),flags,0)
  if row.Error==nil && e!=0 || row.Error!=nil && !(*row.Error=="exists"&&e==syscall.EEXIST || *row.Error=="missing"&&e==syscall.ENOENT){panic(e)}
  for i,want:=range row.After {
   got,err:=os.ReadFile(paths[i])
   if want==nil {if !os.IsNotExist(err){panic("missing file expected")};continue}
   check(err);if string(got)!=*want{panic("rename contents")}
   check(os.Remove(paths[i]))
  }
 }
 fmt.Println("SEMIO_LINUX_GO_RENAME_PASS")
}

func verifyGroup(name string, body func()) (passed bool) {
 defer func(){if failure:=recover();failure!=nil {fmt.Printf("SEMIO_LINUX_GROUP_FAIL %s: %v\n",name,failure)}}()
 body()
 return true
}

func verify() {
 check(os.MkdirAll("/tmp",01777))
 check(os.MkdirAll("/work/.🧬semio/🦑️repo",0755))
 check(os.WriteFile("/work/package.json",[]byte(`{"workspaces":[]}`),0644))
 check(os.WriteFile("/work/📋️project.json",[]byte("{}"),0644))
 check(os.Chdir("/work"))
 check(os.MkdirAll("/work/artifacts",0700))
 check(os.Setenv("SEMIO_TEST_ARTIFACT_DIR","/work/artifacts"))
 if len(command("--help")) < 100 { panic("root help") }
 var workloads []struct{ ID string `json:"id"`; Sessions []struct{ID string} `json:"sessions"` }
 check(json.Unmarshal(command("concurrency","list","--json","--lang=de"),&workloads))
 if len(workloads)<1 || len(workloads[0].Sessions)<1 { panic("workloads missing") }
 if !bytes.Contains(command("incremental","list","--lang=de"),[]byte("Szenario")) { panic("German incremental listing") }
 if data,err:=os.ReadFile("/update-vectors.json");err==nil {
  var fixture struct{Files,ExpectedRustDirectories []string}
  check(json.Unmarshal(data,&fixture))
  base:="/work/update [Ω]"
  for _,rel:=range fixture.Files {file:=filepath.Join(base,rel);check(os.MkdirAll(filepath.Dir(file),0755));check(os.WriteFile(file,nil,0600))}
  check(os.MkdirAll(filepath.Join(base,".github"),0755))
  check(os.WriteFile(filepath.Join(base,".github/dependabot.yml"),[]byte("version: 2\nupdates:\n  - package-ecosystem: cargo\n    directories:\n      - /crates/*\n      - /crates/one\n"),0600))
  var result struct{Version int; Mode string; Steps []struct{Manifest,Tool string;Args []string}}
  check(json.Unmarshal(command("--repo",base,"update","rust","--json"),&result))
  if result.Version!=1||result.Mode!="plan"||len(result.Steps)!=len(fixture.ExpectedRustDirectories){panic("update shape")}
  for i,dir:=range fixture.ExpectedRustDirectories {step:=result.Steps[i];if step.Manifest!=dir+"/Cargo.toml"||step.Tool!="cargo"||len(step.Args)!=1||step.Args[0]!="update"{panic("unexpected update")}}
  fmt.Println("SEMIO_UPDATE_LINUX_PASS")
 }
 if _,err:=os.Stat("/scheduler-only"); err==nil {
  check(os.Setenv("SEMIO_SCHEDULER_DIRECTORY","/tmp/absent-scheduler"))
  var report struct{Sections struct{Scheduler struct{Budget int64 `json:"budgetMegabytes"`; Running int `json:"running"`}}}
  check(json.Unmarshal(command("fleet","status","--section=scheduler","--json"),&report))
  if report.Sections.Scheduler.Budget<=0 || report.Sections.Scheduler.Running!=0 {panic("invalid native scheduler detail")}
  if !bytes.Contains(command("fleet","status","--section=scheduler","--lang=de"),[]byte("Planer:")) {panic("German scheduler section")}
  if _,err:=os.Stat("/tmp/absent-scheduler");!os.IsNotExist(err){panic("read mutated scheduler storage")}
  fmt.Println("SEMIO_NATIVE_FLEET_SCHEDULER_PASS")
 }
 globalOptions,globalErr:=os.ReadFile("/mcp-global-options.json")
 if globalErr!=nil && !os.IsNotExist(globalErr) {check(globalErr)}
 args:=[]string{"mcp","--repo","/work"}
 if globalErr==nil {args=[]string{"--lang","en","--repo=/work","mcp"}}
 cmd := exec.Command("/repo",args...)
 cmd.Env=append(os.Environ(),"SEMIO_LANGUAGE=en","SEMIO_REPO_MCP_CLIENT=codex")
 input,err:=cmd.StdinPipe();check(err)
 output,err:=cmd.StdoutPipe();check(err)
 var diag bytes.Buffer
 cmd.Stderr=&diag
 check(cmd.Start())
 defer cmd.Process.Kill()
 rd:=bufio.NewReader(output)
 send:=func(s string){_,err:=fmt.Fprintln(input,s);check(err)}
 response:=func() map[string]any {
  line,err:=rd.ReadBytes(10);if err!=nil{cmd.Wait();panic(fmt.Sprintf("MCP reply: %v: %s",err,diag.String()))}
  var row map[string]any
  check(json.Unmarshal(line,&row))
  if row["error"]!=nil {panic(fmt.Sprint(row["error"]))}
  return row["result"].(map[string]any)
 }
 send(`{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"linux-guest","version":"1"}}}`)
 if response()["protocolVersion"]==nil {panic("MCP negotiation")}
 send(`{"jsonrpc":"2.0","method":"notifications/initialized"}`)
 send(`{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}`)
 firstPage:=response()
 tools:=firstPage["tools"].([]any)
 if len(tools)<1 {panic("MCP discovery")}
 if _,err:=os.Stat("/mcp-stage-only");err==nil {
  verifyStageDiscovery(firstPage,func(cursor string,id int) map[string]any {
   message,err:=json.Marshal(map[string]any{"jsonrpc":"2.0","id":id,"method":"tools/list","params":map[string]any{"cursor":cursor}});check(err)
   send(string(message))
   return response()
  })
 }
 if globalErr==nil {
  send(`{"jsonrpc":"2.0","id":30,"method":"tasks/list","params":{}}`)
  if tasks,ok:=response()["tasks"].([]any);!ok || len(tasks)!=0 {panic("new MCP session should have an empty task list")}
  fmt.Println("SEMIO_LINUX_MCP_GLOBAL_TASKS_PASS")
 }
 check(input.Close());check(cmd.Wait())
 if globalErr==nil {verifyGlobalOptions(globalOptions)}
 failures:=[]string{}
 group:=func(name string,body func()){if !verifyGroup(name,body){failures=append(failures,name)}}
 if _,err:=os.Stat("/observer/verify-mcp-activity-headless.ts");err==nil {
  group("mcp-roots",func(){verifyClientRoots("/repo","/work/root-proof")})
  group("mcp-observer",verifyObserver)
 }else if !os.IsNotExist(err){check(err)}
 if _,err:=os.Stat("/native-tests");err==nil {
  results,err:=exec.Command("/native-tests","linux_rename","--test-threads=1").CombinedOutput()
  if err!=nil || !bytes.Contains(results,[]byte("1 passed")) {panic(string(results))}
  fmt.Println("SEMIO_LINUX_RENAME_PASS")
 }
 renameOracle()
 if _,err:=os.Stat("/integrated-release/placement-cases.json");err==nil {
  group("stage",verifyIntegratedStages)
  group("mcp-bench",verifyIntegratedBench)
  group("cache",verifyIntegratedCache)
  group("placement",verifyIntegratedPlacement)
  group("fleet-output",verifyFleetOutputActor)
  group("graph-requests",verifyGraphRequests)
 } else if !os.IsNotExist(err) {check(err)}
 if _,err:=os.Stat("/cli-tests");err==nil {
  for _,filter:=range []string{"installation::tests","native_query_output_matches","native_status_matches_neutral_route","status_reader_accepts_only"} {
   results,err:=exec.Command("/cli-tests",filter,"--test-threads=1").CombinedOutput()
   if err!=nil || bytes.Contains(results,[]byte("0 passed;")) {panic(string(results))}
   fmt.Printf("SEMIO_LINUX_CLI_TESTS %s %s\n",filter,strings.TrimSpace(string(results[bytes.LastIndex(results,[]byte("test result:")):])))
  }
 }
 if _,err:=os.Stat("/workspace-tests");err==nil {
  results,err:=exec.Command("/workspace-tests","--test-threads=1").CombinedOutput()
  if err!=nil {panic(string(results))}
  fmt.Printf("SEMIO_LINUX_WORKSPACE_TESTS %s\n",strings.TrimSpace(string(results[bytes.LastIndex(results,[]byte("test result:")):])))
 }
 if _,err:=os.Stat("/work/run.ts");err==nil {
  check(os.WriteFile("/work/package.json",[]byte(`{"workspaces":["p/core"]}`),0600))
  env:=append(os.Environ(),"SEMIO_WORKSPACE_ROOT=/work","REPO_ROOT=/work","SEMIO_RUNTIME_CACHE=/work/user-cache","SEMIO_FLEET_STORE_ROOT=/fleet","CARGO_NET_OFFLINE=true","SEMIO_LANGUAGE=en","HOME=/root","PATH=/usr/bin:/bin:/sbin")
  _,missing:=os.Stat("/expect-missing-lib")
  if _,err:=os.Stat("/cold-light");err==nil {
    cmd:=exec.Command("/repo","tools","exec","--light","bun","--","-e","process.stdout.write('cold native tool')")
    cmd.Env=env;var diag bytes.Buffer;cmd.Stderr=&diag
    out,err:=cmd.Output()
    if missing==nil {
      exit,ok:=err.(*exec.ExitError)
      if !ok||exit.ExitCode()!=2||!strings.Contains(diag.String(),"The provisioned bun reports")||strings.Contains(diag.String(),"backend unavailable"){panic(fmt.Sprintf("cold light refusal: %v %s",err,diag.String()))}
      fmt.Println("SEMIO_COLD_LIGHT_REFUSAL")
    } else {
      if err!=nil||string(out)!="cold native tool"{panic(fmt.Sprintf("cold light: %q %v %s",out,err,diag.String()))}
      if !strings.Contains(diag.String(),"Provisioning bun"){panic("no first-use provision")}
      fmt.Println("SEMIO_COLD_LIGHT_PASS")
    }
  }
  for i:=0;i<2;i++ {
   cmd:=exec.Command("/repo","/work/run.ts","space word","🌍");cmd.Env=env;var stderr bytes.Buffer;cmd.Stderr=io.MultiWriter(os.Stderr,&stderr)
   fmt.Printf("Checking Linux Bun invocation %d\n",i+1)
   data,err:=cmd.Output()
   if missing==nil {
    failure,ok:=err.(*exec.ExitError)
    if !ok || failure.ExitCode()!=2 || !strings.Contains(stderr.String(),"The provisioned bun reports") || strings.Contains(stderr.String(),"network access is disabled"){panic(fmt.Sprintf("incorrect runtime refusal: %v %s",err,stderr.String()))}
    fmt.Println("SEMIO_LINUX_PROBE_REFUSAL");break
   }
   if err!=nil || strings.TrimSpace(string(data))!=`["linux native import","space word","🌍"]` {panic(fmt.Sprintf("cold Bun %d: %s %s %v",i,data,stderr.String(),err))}
   if i==1 && strings.Contains(stderr.String(),"Provisioning bun"){panic("runtime provisioned twice")}
  }
  if missing!=nil {
  link,err:=filepath.EvalSymlinks("/work/node_modules/@native/cold");check(err)
  if link!="/work/p/core"{panic(link)}
  executables,err:=filepath.Glob("/work/user-cache/bun/*/bun");check(err)
  if len(executables)!=1{panic("expected pinned Bun installation")}
  if _,err:=os.Stat("/opaque-tail.json");err==nil {
   verifyOpaqueScript(executables[0],env)
  } else {
  runner:=exec.Command(executables[0],"test","./public-process.test.ts")
  runner.Env=append(env,"SEMIO_REPO_PROFILE=json","SEMIO_TOOL_BUN="+executables[0],"PATH=/:"+filepath.Dir(executables[0])+":/usr/bin:/bin:/sbin")
  cases,err:=runner.CombinedOutput()
  if err!=nil || !bytes.Contains(cases,[]byte("(pass) managed graph and source workers")) || !bytes.Contains(cases,[]byte("0 fail")){panic(fmt.Sprintf("public process: %s %v",cases,err))}
  fmt.Println("SEMIO_LINUX_PUBLIC_PROCESS_PASS")
  }
  fmt.Println("SEMIO_LINUX_COLD_RUNTIME_PASS")
  }
 }
 for _,area:=range []string{"fleet","terminal","daemon"} {
  path:="/test-"+area
  if _,err:=os.Stat(path);err!=nil{continue}
  cmd:=exec.Command(path,"--test-threads=2");cmd.Env=append(os.Environ(),"SEMIO_WORKSPACE_ROOT=/work","HOME=/root","PATH=/usr/bin:/bin:/sbin")
  if area=="terminal"{manifest,err:=os.ReadFile("/dashboard-terminal-root");check(err);cmd.Env=append(cmd.Env,"CARGO_MANIFEST_DIR="+string(manifest))}
  output,err:=cmd.CombinedOutput()
  if err!=nil || bytes.Contains(output,[]byte("ok. 0 passed;")) {fmt.Printf("SEMIO_LINUX_DASHBOARD_FAIL %s\n%s\n",area,output);continue}
  fmt.Printf("SEMIO_LINUX_DASHBOARD_PASS %s %s\n",area,strings.TrimSpace(string(output[bytes.LastIndex(output,[]byte("test result:")):])))
 }
 group("devcontainer",verifyDevcontainer)
 if len(failures)>0 {panic("independent groups failed: "+strings.Join(failures,", "))}
 kernel,err:=os.ReadFile("/proc/sys/kernel/osrelease");check(err)
 fmt.Printf("SEMIO_LINUX_PASS kernel=%s arch=%s workloads=%d mcpToolsFirstPage=%d\n",strings.TrimSpace(string(kernel)),runtime.GOARCH,len(workloads),len(tools))
}

func verifyOpaqueScript(executable string, env []string) {
 var tail struct{UnixBytes []int; Following []string}
 var failure struct{Program string; ExitCode int}
 for name,into:=range map[string]any{"opaque-tail.json":&tail,"launch-error.json":&failure}{
  raw,err:=os.ReadFile("/"+name);check(err);check(json.Unmarshal(raw,into))
 }
 raw:=make([]byte,len(tail.UnixBytes));for i,word:=range tail.UnixBytes{raw[i]=byte(word)}
 args:=append([]string{string(raw)},tail.Following...)
 rawPath:="/work/raw-"+string(raw)+".ts"
 check(os.WriteFile(rawPath,[]byte(""),0644))
 originalReceipt,err:=os.ReadFile(filepath.Join(filepath.Dir(executable),".toolchain.json"));check(err)
 var receipt map[string]any;check(json.Unmarshal(originalReceipt,&receipt))
 update:=func(program []byte){
  check(os.WriteFile(executable,program,0755))
  receipt["bytes"]=len(program);receipt["executable"]=fmt.Sprintf("%x",sha256.Sum256(program))
  value,err:=json.Marshal(receipt);check(err)
  check(os.WriteFile(filepath.Join(filepath.Dir(executable),".toolchain.json"),value,0600))
 }
 update([]byte("#!/bin/sh\nprintf '%s\\0' \"$@\" | /bin/busybox od -An -tx1 -v\n"))
 for _,file:=range []string{"/work/run.ts",rawPath} {
  given:=append([]string{file},args...)
  reference:=exec.Command(executable,given...)
  reference.Env=env
  expected,err:=reference.Output();check(err)
  cmd:=exec.Command("/repo",given...)
  cmd.Env=env
  var stderr bytes.Buffer
  cmd.Stderr=&stderr
  actual,err:=cmd.Output()
  if err!=nil||!bytes.Equal(actual,expected){panic(fmt.Sprintf("opaque script: got %q; want %q; %v %s",actual,expected,err,stderr.String()))}
 }
 update([]byte("#!/"+failure.Program+"\n"))
 if err:=exec.Command(executable).Run();!os.IsNotExist(err){panic(fmt.Sprintf("expected missing interpreter from kernel: %v",err))}
 cmd:=exec.Command("/repo","/work/run.ts","space word")
 cmd.Env=env
 var stderr bytes.Buffer
 cmd.Stderr=&stderr
 actual,err:=cmd.Output()
 exit,ok:=err.(*exec.ExitError)
 if !ok||exit.ExitCode()!=failure.ExitCode||len(actual)!=0||!strings.Contains(stderr.String(),"Cannot start runtime")||!strings.Contains(stderr.String(),"Start der Laufzeit fehlgeschlagen"){panic(fmt.Sprintf("launch refusal: %q %v %s",actual,err,stderr.String()))}
 fmt.Println("SEMIO_LINUX_SCRIPT_OPAQUE_PASS")
}

func verifyDevcontainer() {
 if _,err:=os.Stat("/runc");err!=nil{return}
 const work="/oci-root/workspaces/semio"
 check(os.MkdirAll(work+"/.🧬semio/🦑️repo",0755))
 for _,name:=range []string{"package.json","📋️project.json"}{
    data,err:=os.ReadFile("/work/"+name);check(err);check(os.WriteFile(work+"/"+name,data,0644))
 }
 check(os.Chown(work,1000,1000))
 const frontend="/oci-root/usr/local/bin/repo"
 if _,err:=os.Stat(frontend);os.IsNotExist(err){
   data,err:=os.ReadFile("/repo");check(err)
   check(os.WriteFile(frontend,data,0755))
 }else{check(err)}
 check(os.MkdirAll("/bundle",0700))
 check(os.MkdirAll("/run/runc",0700))
 check(os.MkdirAll("/sys/fs/cgroup",0755))
 syscall.Mount("cgroup2","/sys/fs/cgroup","cgroup2",0,"")
 go func(){
   time.Sleep(12*time.Second)
   entropy,_:=os.ReadFile("/proc/sys/kernel/random/entropy_avail")
   fmt.Printf("OCI entropy %s",entropy)
   tasks,_:=filepath.Glob("/proc/[0-9]*/task/*/comm")
   for _,path:=range tasks{
     pid:=filepath.Dir(path);name,_:=os.ReadFile(path)
     if strings.Contains(string(name),"runc"){
       where,_:=os.ReadFile(pid+"/wchan");sc,_:=os.ReadFile(pid+"/syscall")
       fmt.Printf("OCI thread %s %s %s %s\n",pid,strings.TrimSpace(string(name)),where,sc)
     }
   }
 }()
 run:=func(args ...string)[]byte{
   fmt.Println("OCI",args)
   cmd:=exec.Command("/runc",append([]string{"--debug"},args...)...)
   var out bytes.Buffer
   cmd.Stdout=io.MultiWriter(os.Stdout,&out)
   cmd.Stderr=io.MultiWriter(os.Stderr,&out)
   if err:=cmd.Run();err!=nil{panic(fmt.Sprintf("runc %v: %v",args,err))}
   return out.Bytes()
 }
 run("spec","--bundle","/bundle")
 config,err:=os.ReadFile("/bundle/config.json");check(err)
 var spec map[string]any;check(json.Unmarshal(config,&spec));spec["root"]=map[string]any{"path":"/oci-root","readonly":false}
 proc:=spec["process"].(map[string]any)
 proc["terminal"]=false
 proc["cwd"]="/workspaces/semio"
 proc["user"]=map[string]int{"uid":1000,"gid":1000}
 proc["env"]=[]string{"PATH=/usr/local/bin:/usr/bin:/bin","HOME=/home/vscode","DEVCONTAINER=true","SEMIO_WORKSPACE_ROOT=/workspaces/semio","SEMIO_LANGUAGE=en"}
 proc["args"]=[]string{"/bin/bash","-ec",`set -ox pipefail
. /etc/os-release
test "$VERSION_ID" = 24.04
test "$(id -un)" = vscode
test "$PWD" = /workspaces/semio
repo --help >/dev/null
repo --version
repo incremental list --lang=de | grep -q Szenario
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"oci","version":"1"}}}' '{"jsonrpc":"2.0","method":"notifications/initialized"}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' | repo mcp --repo "$PWD" > /tmp/stdio.json
grep -q '"tools"' /tmp/stdio.json
if test -f /mirror/packages.txt; then
 mkdir -p /tmp/apt/lists/partial /tmp/apt/cache/archives/partial
 for suite in noble noble-updates noble-security; do
   echo "deb [arch=arm64 signed-by=/usr/share/keyrings/ubuntu-archive-keyring.gpg] file:/mirror $suite main restricted universe multiverse"
 done > /tmp/apt/sources.list
 opts=(-o Dir::Etc::sourcelist=/tmp/apt/sources.list -o Dir::Etc::sourceparts=- -o Dir::State::lists=/tmp/apt/lists -o Dir::Cache=/tmp/apt/cache -o Acquire::Languages=none -o Acquire::IndexTargets::deb::DEP-11::DefaultEnabled=false -o Debug::NoLocking=true)
 apt-get "${opts[@]}" update --error-on=any
 mapfile -t packages </mirror/packages.txt
 apt-get "${opts[@]}" --simulate --no-install-recommends install "${packages[@]}" >/tmp/apt/transaction
 grep -E 'newly installed|new installs' /tmp/apt/transaction
 echo SEMIO_DEVCONTAINER_APT_PASS
fi
if test -x /usr/local/bin/node; then
 test ! -e /usr/local/bin/repo-build && ! command -v go
 test "$(node --version)" = v24.15.0
 frontend=$(sha256sum /usr/local/bin/repo | cut -d' ' -f1)
 verifier="🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs"
 release_digest=$(sha256sum /usr/local/bin/release-source.json | cut -d' ' -f1)
 set +x
 for iteration in 1 2; do
   SEMIO_SCRIPT_PROCESS_INVOCATION="$(node -e 'console.log(JSON.stringify({version:1,policy:{version:1,owner:"repository:build",maximumElapsedMilliseconds:30000},capabilities:{},deadlineEpochMilliseconds:Date.now()+30000}))')" /usr/local/bin/repo --semio-publish-installation "$frontend" release "$release_digest"
   selected="$(node "$verifier")"
   test "$selected" = "$HOME/.local/bin/repo"
   receipt="$(cat "$HOME/.local/share/semio/repo/current.json")"
   node -e 'const fs=require("node:fs"),root=process.env.HOME+"/.local/share/semio/repo",active=JSON.parse(fs.readFileSync(root+"/current.json")),dir=root+"/g/"+active.generation;if(JSON.parse(fs.readFileSync(dir+"/pair.json")).backend!==null||fs.existsSync(dir+"/repo-build"))process.exit(1)'
   inode="$(stat -c '%i' "$selected")"
   if test "$iteration" = 2; then test "$receipt" = "$first" && test "$inode" = "$first_inode"; fi
   first="$receipt"; first_inode="$inode"
 done
 "$selected" --help >/dev/null
 "$selected" concurrency list --json >/tmp/cases.json
 node -e 'const cases=require("/tmp/cases.json");if(!Array.isArray(cases)||!cases.length)process.exit(1)'
 echo SEMIO_DEVCONTAINER_INSTALL_PASS
fi
echo SEMIO_DEVCONTAINER_PASS`}
 linux:=spec["linux"].(map[string]any)
 delete(linux,"resources")
 config,err=json.Marshal(spec);check(err);check(os.WriteFile("/bundle/config.json",config,0600))
 fmt.Print(string(run("--root","/run/runc","run","--no-pivot","--bundle","/bundle","repo-smoke")))
}

func dashboardMemorySample() (total, available, oom int64) {
 mem,err:=os.ReadFile("/proc/meminfo");check(err)
 stats,err:=os.ReadFile("/proc/vmstat");check(err)
 for _,line:=range strings.Split(string(mem),"\n"){
  if strings.HasPrefix(line,"MemTotal:"){_,err=fmt.Sscanf(line,"MemTotal: %d",&total);check(err)}
  if strings.HasPrefix(line,"MemAvailable:"){_,err=fmt.Sscanf(line,"MemAvailable: %d",&available);check(err)}
 }
 oom=-1
 for _,line:=range strings.Split(string(stats),"\n"){
  if strings.HasPrefix(line,"oom_kill "){_,err=fmt.Sscanf(line,"oom_kill %d",&oom);check(err);break}
 }
 if total==0||oom<0 {panic("Linux did not expose a complete guest memory sample")}
 return
}

func measureDashboardMemory() func() {
 if _,err:=os.Stat("/dashboard-measure-memory");err!=nil {return func(){}}
 done,finished:=make(chan struct{}),make(chan struct{})
 go func(){
  defer close(finished)
  total,minAvailable,_:=dashboardMemorySample()
  ticker:=time.NewTicker(100*time.Millisecond)
  defer ticker.Stop()
  for {
   select{
   case <-ticker.C:
    _,available,_:=dashboardMemorySample();minAvailable=min(minAvailable,available)
   case <-done:
    _,available,oom:=dashboardMemorySample()
    fmt.Printf("SEMIO_DASHBOARD_MEMORY total_kib=%d min_available_kib=%d oom_kills=%d\n",total,min(minAvailable,available),oom)
    return
   }
  }
 }()
 return func(){close(done);<-finished}
}

func verifyDashboardHuman() {
 manifest,err:=os.ReadFile("/dashboard-journeys-root");check(err)
 check(os.MkdirAll("/a",0700))
 check(os.MkdirAll("/root",0700))
 args:=[]string{"--test-threads=2","--nocapture","a_selected_overview_task_can_be_stopped","the_fleet_shows_live_detail","a_localized_form_submits","a_draft_starts_and_is_discarded","a_read_only_repository_action_runs"}
 wanted:="5 passed; 0 failed"
 if count,err:=os.ReadFile("/dashboard-all-journeys");err==nil {
  args=[]string{"--test-threads=1","--nocapture"}
  filtered:="0"
  if skipped,err:=os.ReadFile("/dashboard-skipped-journey");err==nil {
   args=append(args,"--skip",string(skipped)); filtered="1"
  }
  wanted=string(count)+" passed; 0 failed; 0 ignored; 0 measured; "+filtered+" filtered out"
 } else if selected,err:=os.ReadFile("/dashboard-selected-journey");err==nil {
  args=[]string{"--nocapture","--exact",string(selected)}
  wanted="1 passed; 0 failed"
 }
 cmd:=exec.Command("/dash-journeys",args...)
 cmd.Env=append(os.Environ(),"SEMIO_TEST_ARTIFACT_DIR=/a","SEMIO_TEST_CLI=/semio","CARGO_MANIFEST_DIR="+string(manifest),"HOME=/root","PATH=/usr/bin:/bin:/sbin")
 if _,err:=os.Stat("/dashboard-stale-go");err==nil {cmd.Env=append(cmd.Env,"SEMIO_REPO_IMPLEMENTATION=go")}
 if _,err:=os.Stat("/usr/bin/repo");err==nil {cmd.Env=append(cmd.Env,"SEMIO_TOOL_REPO=/usr/bin/repo")}
 var output bytes.Buffer
 streams:=io.MultiWriter(os.Stdout,&output)
 cmd.Stdout,cmd.Stderr=streams,streams
 memory:=measureDashboardMemory()
 err=cmd.Run()
 memory()
 check(err)
 if !bytes.Contains(output.Bytes(),[]byte(wanted)){panic("dashboard journeys did not all run")}
 if _,err:=os.Stat("/dash-load");err==nil {
    load:=exec.Command("/dash-load","--test-threads=1","--nocapture","a_warm_launcher_stays_responsive","a_view_stays_connected","typing_in_the_launcher")
    load.Env=cmd.Env
    report,err:=load.CombinedOutput()
    fmt.Print(string(report))
    check(err)
    if !bytes.Contains(report,[]byte("3 passed; 0 failed")){panic("dashboard load journeys did not all run")}
 }
 fmt.Println("SEMIO_LINUX_DASHBOARD_HUMAN_PASS")
}

func verifyFleetReaders() {
 data,err:=os.ReadFile("/fleet-readers-fixture.json");check(err)
 var vector struct {
  NowMs int64
  AbsentOrigin string
  Expected struct { Origins map[string]map[string][]int; Fleet map[string][]int }
 }
 check(json.Unmarshal(data,&vector))
 for _,section:=range []string{"workers","rates"} {
  began:=time.Now()
  raw,err:=exec.Command("/repo","--read-fleet",section,"/f",fmt.Sprint(vector.NowMs)).CombinedOutput()
  if err!=nil{panic(fmt.Sprintf("native %s: %v %s",section,err,raw))}
  complete:=false
  taken:=map[string]map[string][]int{}
  status:=map[string]string{}
  for _,line:=range strings.Split(strings.TrimSpace(string(raw)),"\n") {
   var message struct{Type string; Origin string; Totals map[string][]int; Complete bool; Row struct{Origin string; Liveness string; Attempts int}}
   check(json.Unmarshal([]byte(line),&message))
   switch message.Type {
   case "origin":if message.Totals!=nil{taken[message.Origin]=message.Totals}
   case "row":status[message.Row.Origin]=message.Row.Liveness;if message.Row.Origin!=vector.AbsentOrigin&&message.Row.Attempts!=7{panic("worker attempt count changed")}
   case "complete":complete=message.Complete
   }
  }
  if !complete {panic("reader did not complete")}
  if section=="workers" {
   if len(status)!=3||status[vector.AbsentOrigin]!="absent"||status["g1-a"]!="working"||status["g1-c"]!="working"{panic(fmt.Sprint(status))}
  } else {
   if len(taken)!=len(vector.Expected.Origins){panic("rates origin count changed")}
   for metric,fleet:=range vector.Expected.Fleet {
    sum:=make([]int,len(fleet))
    for origin,expected:=range vector.Expected.Origins {
     values:=taken[origin][metric]
     if fmt.Sprint(values)!=fmt.Sprint(expected[metric]){panic(fmt.Sprintf("%s %s %v",origin,metric,values))}
     for index,value:=range values{sum[index]+=value}
    }
    if fmt.Sprint(sum)!=fmt.Sprint(fleet){panic(fmt.Sprintf("%s total %v",metric,sum))}
   }
  }
  fmt.Printf("SEMIO_LINUX_FLEET_READER %s %s\n",section,time.Since(began))
 }
 fmt.Println("SEMIO_LINUX_FLEET_READERS_PASS")
 if _,err:=os.Stat("/fleet-backlog-fixture.json");err==nil{verifyFleetBacklog()}
 if _,err:=os.Stat("/sealed-drift-fixture.json");err==nil{verifySealedDrift()}
 if _,err:=os.Stat("/guest-records.mjs");err==nil{
  raw,err:=exec.Command("/usr/bin/bun","/guest-records.mjs").CombinedOutput()
  if err!=nil{panic(fmt.Sprintf("bounded records: %v %s",err,raw))}
  fmt.Print(string(raw))
 }
}

func verifyFleetBacklog() {
 data,err:=os.ReadFile("/fleet-backlog-fixture.json");check(err)
 var vector struct{NowMs int64; NativeCandidates []string}
 check(json.Unmarshal(data,&vector))
 started:=time.Now()
 raw,err:=exec.Command("/repo","--read-fleet","backlog","/b",fmt.Sprint(vector.NowMs)).CombinedOutput()
 if err!=nil{panic(fmt.Sprintf("native backlog: %v %s",err,raw))}
 seen:=[]string{};complete:=false
 for _,line:=range strings.Split(strings.TrimSpace(string(raw)),"\n"){
  var message struct{Type string; Complete bool; Events []struct{Path string}}
  check(json.Unmarshal([]byte(line),&message))
  if message.Type=="complete"{complete=message.Complete}
  for _,event:=range message.Events{
   _,relative,found:=strings.Cut(event.Path,"/T/")
   if !found{panic("native backlog did not preserve the path")}
   seen=append(seen,relative)
  }
 }
 sort.Strings(seen);sort.Strings(vector.NativeCandidates)
 if !complete||fmt.Sprint(seen)!=fmt.Sprint(vector.NativeCandidates){panic(fmt.Sprintf("native backlog changed: %v",seen))}
 fmt.Printf("SEMIO_LINUX_FLEET_BACKLOG_PASS %s\n",time.Since(started))
}

func verifySealedDrift() {
 data,err:=os.ReadFile("/sealed-drift-fixture.json");check(err)
 var vector struct {
  Files map[string]string
  Rewrite map[string]string
  Listing,Appeared,Manager string
  Absent,Expected []string
  Listed [][2]string
 }
 check(json.Unmarshal(data,&vector))
 const root="/sealed-checkout"
 put:=func(path,text string){path=filepath.Join(root,path);check(os.MkdirAll(filepath.Dir(path),0755));check(os.WriteFile(path,[]byte(text),0600))}
 paths:=[]string{}
 for path,text:=range vector.Files{put(path,text);paths=append(paths,path)}
 sort.Strings(paths)
 digest:=func(data []byte)string{return fmt.Sprintf("%x",sha256.Sum256(data))}
 files:=[][3]string{}
 for _,path:=range paths{
  current,err:=os.Lstat(filepath.Join(root,path));check(err)
  info:=current.Sys().(*syscall.Stat_t)
  stamp:=fmt.Sprintf("%d:%d:%d:%d:%d:%d",info.Dev,info.Ino,info.Size,info.Nlink,info.Mtim.Nano(),info.Ctim.Nano())
  files=append(files,[3]string{path,digest([]byte(vector.Files[path])),stamp})
 }
 current,err:=os.Lstat(root);check(err)
 info:=current.Sys().(*syscall.Stat_t)
 dirs:=[][3]string{{"",fmt.Sprint(info.Dev),fmt.Sprint(info.Ino)}}
 listing,err:=json.Marshal(vector.Listed);check(err)
 tree:=map[string]any{"files":files,"directories":dirs,"listings":[][2]string{{vector.Listing,digest(listing)}},"absent":vector.Absent}
 for path,text:=range vector.Rewrite{put(path,text)}
 put(vector.Listing+"/new.txt","listing change");put(vector.Appeared,"now present")
 input,err:=json.Marshal(map[string]any{"trees":[]any{tree},"stampedFiles":[]string{vector.Manager}});check(err)
 cmd:=exec.Command("/repo","--read-fleet","sealed",root,"8000")
 cmd.Stdin=bytes.NewReader(input)
 started:=time.Now();raw,err:=cmd.CombinedOutput()
 if err!=nil{panic(fmt.Sprintf("native sealed drift: %v %s",err,raw))}
 complete:=false
 var changed []string
 for _,line:=range strings.Split(strings.TrimSpace(string(raw)),"\n"){
  var message struct{Type string; Index int; Complete bool; Changed []string}
  check(json.Unmarshal([]byte(line),&message))
  if message.Type=="complete"{complete=message.Complete}
  if message.Type=="drift"&&message.Index==0{changed=message.Changed}
 }
 if !complete||fmt.Sprint(changed)!=fmt.Sprint(vector.Expected){panic(fmt.Sprintf("native sealed drift changed: %v",changed))}
 fmt.Printf("SEMIO_LINUX_SEALED_DRIFT_PASS %s\n",time.Since(started))
}

func verifyHostCapacity() {
 check(os.MkdirAll("/work/.🧬semio/🦑️repo",0755))
 check(os.WriteFile("/work/package.json",[]byte(`{"workspaces":[]}`),0644))
 check(os.WriteFile("/work/📋️project.json",[]byte("{}"),0644))
 check(os.Chdir("/work"))
 check(os.Setenv("SEMIO_HOST_CAPACITY_DIRECTORY","/tmp/machine-capacity-absent"))
 var observation struct {
  Host struct { Platform string; Cores, TotalMegabytes, AvailableMegabytes int64; AttachedImages *int64 }
  Grants, Waiters []json.RawMessage
  Evaluation struct { FloorMegabytes int64 }
 }
 check(json.Unmarshal(command("--read-host-capacity-v1","/work"),&observation))
 raw,err:=os.ReadFile("/proc/meminfo");check(err)
 var kilobytes int64
 _,err=fmt.Sscanf(string(raw),"MemTotal: %d kB",&kilobytes);check(err)
 host:=observation.Host
 if host.Platform!="linux" || host.Cores!=2 || host.TotalMegabytes!=kilobytes/1024 || host.AvailableMegabytes<0 || host.AvailableMegabytes>host.TotalMegabytes || host.AttachedImages!=nil || len(observation.Grants)!=0 || len(observation.Waiters)!=0 {panic(fmt.Sprintf("host counters %+v",host))}
 var leases struct { Admission struct { FloorMegabytes int64; Grants, Waiters []json.RawMessage } }
 check(json.Unmarshal(command("leases","status","--json"),&leases))
 if leases.Admission.FloorMegabytes!=observation.Evaluation.FloorMegabytes || len(leases.Admission.Grants)!=0 || len(leases.Admission.Waiters)!=0 {panic("lease admission projection")}
 data:=command("capacity","status","--json")
 var capacity map[string]json.RawMessage
 check(json.Unmarshal(data,&capacity))
 for _,key:= range []string{"host","grants","waiters","evaluation","idleGrants","warden","disk","sessions","unitWaits","estimates"} {
  if capacity[key]==nil{panic("missing capacity section "+key)}
 }
 if len(capacity)!=10||!bytes.Contains(command("capacity","status","--lang=de"),[]byte("Platten-Wasserstände")){panic("public capacity status shape or German rendering")}
 if _,err:=os.Stat("/tmp/machine-capacity-absent");!os.IsNotExist(err){panic("read mutated the guest capacity directory")}
 fmt.Printf("SEMIO_LINUX_NATIVE_CAPACITY_PASS cores=%d total=%d available=%d floor=%d\n",host.Cores,host.TotalMegabytes,host.AvailableMegabytes,leases.Admission.FloorMegabytes)
}

func verifyLandStatus() {
 var fixture struct{Door string; Locks struct{Root,DirectoryPrefix,OwnerFile string}}
 data,err:=os.ReadFile("/land-status");check(err)
 check(json.Unmarshal(data,&fixture))
 check(os.WriteFile("/work/package.json",[]byte(`{"workspaces":[]}`),0600))
 check(os.WriteFile("/work/📋️project.json",[]byte("{}"),0600))
 check(os.Setenv("HOME","/work"));check(os.Setenv("PATH","/work"))
 type Read struct{Id,Command string; EtaMs *int64}
 type Lock struct{Area,Owner string}
 read:=func()struct{Version int; Reads []Read; Locks []Lock} {
  var status struct{Version int; Reads []Read; Locks []Lock}
  check(json.Unmarshal(command("--repo","/work","land","status","--json"),&status))
  if status.Version!=1{panic("landing status version")}
  return status
 }
 if read().Reads==nil{panic("missing door must be empty")}
 check(os.MkdirAll(filepath.Dir(fixture.Door),0700))
 check(os.WriteFile(fixture.Door,[]byte("file in place of directory"),0600))
 if read().Reads!=nil{panic("unreadable door must be unknown")}
 check(os.Remove(fixture.Door));check(os.Mkdir(fixture.Door,0700))
 now:=time.Now().UnixMilli()
 progress:=fmt.Sprintf(`{"phase":"owners","done":1,"total":4,"advancedMs":%d,"beats":0,"beatMs":%d,"finishDone":1,"finishTotal":4}`,now,now)
 pid:=os.Getpid()
 for i,started:=range []int64{now-1000,now-120000} {
  token:=fmt.Sprintf("%024x",i+1)
  row:=fmt.Sprintf(`{"version":1,"token":%q,"state":"held","ticket":%d,"holder":{"pid":%d,"command":"native land smoke","startedMs":%d,"digest":""}}`,token,i+1,pid,started)
  check(os.WriteFile(filepath.Join(fixture.Door,token+".json"),[]byte(row),0600))
  check(os.WriteFile(filepath.Join(fixture.Door,token+".progress.json"),[]byte(progress),0600))
 }
 lock:=filepath.Join("/work",fixture.Locks.Root,fixture.Locks.DirectoryPrefix+"a")
 check(os.MkdirAll(lock,0700))
 check(os.WriteFile(filepath.Join(lock,fixture.Locks.OwnerFile),[]byte("linux owner\n"),0600))
 state:=read()
 if len(state.Reads)!=1 || state.Reads[0].Id!=fmt.Sprintf("pid %d",pid) || state.Reads[0].EtaMs==nil || *state.Reads[0].EtaMs<now {panic(fmt.Sprintf("landing holder or ETA: %+v",state))}
 if len(state.Locks)!=1 || state.Locks[0]!=(Lock{"a","linux owner"}) {panic(state.Locks)}
 if !bytes.Contains(command("--repo","/work","land","status","--lang=de"),[]byte("linux owner")) {panic("localized landing display")}
 fmt.Println("SEMIO_LINUX_LAND_STATUS_PASS")
}

func holdObserverExec(ready, release string, args []string) int {
 runtime.LockOSThread()
 defer runtime.UnlockOSThread()
 child:=exec.Command("/repo",args...)
 child.Stdin,child.Stdout,child.Stderr=os.Stdin,os.Stdout,os.Stderr
 child.SysProcAttr=&syscall.SysProcAttr{Ptrace:true}
 check(child.Start())
 pid:=child.Process.Pid
 defer child.Process.Release()
 var status syscall.WaitStatus
 _,err:=syscall.Wait4(pid,&status,0,nil);check(err)
 if !status.Stopped(){panic("observer client startup was not held")}
 check(syscall.PtraceSetOptions(pid,syscall.PTRACE_O_TRACECLONE|syscall.PTRACE_O_TRACEFORK|syscall.PTRACE_O_TRACEVFORK|syscall.PTRACE_O_TRACEEXEC|syscall.PTRACE_O_EXITKILL))
 check(syscall.PtraceCont(pid,0))
 bound:=time.Now().Add(20*time.Second)
 held:=0
 for time.Now().Before(bound){
  if held!=0 {
   if _,err:=os.Stat(release);err==nil{check(syscall.PtraceCont(held,0));held=0}else if !os.IsNotExist(err){check(err)}
  }
  owner,err:=syscall.Wait4(-1,&status,syscall.WALL|syscall.WNOHANG,nil)
  if err==syscall.EINTR{continue};check(err)
  if owner==0{time.Sleep(time.Millisecond);continue}
  if owner==pid&&(status.Exited()||status.Signaled()){if status.Exited(){return status.ExitStatus()};return 128+int(status.Signal())}
  if !status.Stopped(){continue}
  signal:=status.StopSignal()
  if signal==syscall.SIGTRAP&&status.TrapCause()==syscall.PTRACE_EVENT_EXEC&&owner!=pid&&held==0 {
   command,err:=os.ReadFile(fmt.Sprintf("/proc/%d/cmdline",owner));check(err)
   if bytes.Contains(command,[]byte("\x00test-file\x00")){
    held=owner;check(os.WriteFile(ready,[]byte(fmt.Sprint(owner)),0600));continue
   }
  }
  if signal==syscall.SIGTRAP||signal==syscall.SIGSTOP{signal=0}
  if err:=syscall.PtraceCont(owner,int(signal));err!=syscall.ESRCH{check(err)}
 }
 panic("held observer exceeded deadline")
}

func main() {
 if len(os.Args)>5&&os.Args[1]=="--held-observer" { os.Exit(holdObserverExec(os.Args[2],os.Args[3],os.Args[4:])) }
 for _, mount:=range [][2]string{{"devtmpfs","/dev"},{"proc","/proc"},{"sysfs","/sys"}} {
  os.MkdirAll(mount[1],0755)
  syscall.Mount(mount[0],mount[1],mount[0],0,"")
 }
 os.MkdirAll("/dev/pts",0755);syscall.Mount("devpts","/dev/pts","devpts",0,"mode=0620")
 os.MkdirAll("/dev/shm",01777);syscall.Mount("tmpfs","/dev/shm","tmpfs",0,"mode=1777")
 exec.Command("/bin/busybox","ip","link","set","lo","up").Run()
 for _, mod:=range []string{"virtio_pci","virtio_mmio","virtio_console","virtio_rng"} {
  exec.Command("/bin/busybox","modprobe",mod).Run()
 }
 for attempt:=0;attempt<30;attempt++ {
  out,err:=os.OpenFile("/dev/hvc0",os.O_RDWR,0)
  if err==nil {
   syscall.Dup3(int(out.Fd()),1,0);syscall.Dup3(int(out.Fd()),2,0)
   break
  }
  time.Sleep(100*time.Millisecond)
 }
 timeout:=120*time.Second
 if _,err:=os.Stat("/dashboard-all-journeys");err==nil {timeout=300*time.Second}
 go func(){time.Sleep(timeout);fmt.Println("SEMIO_LINUX_TIMEOUT");syscall.Reboot(syscall.LINUX_REBOOT_CMD_POWER_OFF)}()
 defer func(){
  if r:=recover();r!=nil {fmt.Printf("SEMIO_LINUX_FAIL %v\n",r)}
  syscall.Sync();time.Sleep(150*time.Millisecond);syscall.Reboot(syscall.LINUX_REBOOT_CMD_POWER_OFF)
 }()
 if _,err:=os.Stat("/land-status");err==nil {verifyLandStatus();return}
 if _,err:=os.Stat("/capacity-only");err==nil {verifyHostCapacity();return}
 if _,err:=os.Stat("/units-source-tests");err==nil {
  check(os.MkdirAll("/a",0700))
  cmd:=exec.Command("/units-source-tests","--nocapture")
  cmd.Env=append(os.Environ(),"SEMIO_TEST_ARTIFACT_DIR=/a")
  output,err:=cmd.CombinedOutput()
  fmt.Print(string(output));check(err)
  if !bytes.Contains(output,[]byte("passed; 0 failed")){panic("native source inventory tests did not run")}
  if bytes.Contains(output,[]byte("limits::tests::")){fmt.Println("SEMIO_LINUX_LIMITS_INVENTORY_PASS")}
  if bytes.Contains(output,[]byte("inventory::tests::")){fmt.Println("SEMIO_LINUX_UNITS_INVENTORY_PASS")}
  return
 }
 if _,err:=os.Stat("/dashboard-journeys-root");err==nil {verifyDashboardHuman();return}
 if _,err:=os.Stat("/fleet-readers-fixture.json");err==nil {verifyFleetReaders();return}
 if _,err:=os.Stat(filepath.Clean("/repo"));err!=nil {fmt.Println("SEMIO_LINUX_BOOT");return}
 verify()
}
