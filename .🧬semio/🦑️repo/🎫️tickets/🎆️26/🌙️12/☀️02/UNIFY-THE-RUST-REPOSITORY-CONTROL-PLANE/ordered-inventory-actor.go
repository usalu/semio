package main

import (
 "encoding/json"
 "os"
 w "github.com/usalu/semio/repo/workspace"
)

func main() {
 root, scope := os.Args[1], os.Args[2]
 paths := []string{}
 err := w.VisitConsideredPaths(root, scope, "", false, func() bool { return true }, func(p string) bool { paths = append(paths, p); return true })
 if err != nil { panic(err) }
 glob, err := w.GlobByExtension(root, "**/*", []string{"rs"}, nil, true)
 if err != nil { panic(err) }
 if err := json.NewEncoder(os.Stdout).Encode([][]string{paths,glob}); err != nil { panic(err) }
}
