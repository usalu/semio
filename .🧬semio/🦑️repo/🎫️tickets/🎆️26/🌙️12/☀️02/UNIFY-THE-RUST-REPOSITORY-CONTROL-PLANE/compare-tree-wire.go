package main
import (
    "fmt"
    "os"
    tree "github.com/usalu/semio/repo/tree"
)
func main() {
    input, err := os.ReadFile(os.Args[1])
    if err != nil { panic(err) }
    source, err := tree.ParseTreeSource(input)
    if err != nil { panic(err) }
    result := tree.BuildMonorepoTree(source, tree.TreeBuildOptions{IncludeSections:len(os.Args)>2})
    fmt.Print(tree.CanonicalTreeJSON(result))
}
