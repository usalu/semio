package main

import (
 "context"
 "encoding/json"
 "fmt"
 "os"
 "path/filepath"
 workspace "github.com/usalu/semio/repo/workspace"
)

func main() {
 root,pattern:=os.Args[1],os.Args[2]
 visits:=0
 paths,err:=workspace.FilepathGlobContext(context.Background(),filepath.Join(root,pattern),func(n int){visits=n})
 if err!=nil {panic(err)}
 relative:=make([]string,0,len(paths))
 for _,path:=range paths {name,err:=filepath.Rel(root,path);if err!=nil {panic(err)};relative=append(relative,filepath.ToSlash(name))}
 bytes,err:=json.Marshal(map[string]any{"paths":relative,"visits":visits});if err!=nil {panic(err)};fmt.Println(string(bytes))
}
