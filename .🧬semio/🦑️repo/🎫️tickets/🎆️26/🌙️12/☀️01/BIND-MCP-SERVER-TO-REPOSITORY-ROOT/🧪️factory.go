package main
import (
 "context"
 "os"
 cli "github.com/usalu/semio/repo/cli"
 "github.com/usalu/semio/repo/providers"
)
func main() { if err := cli.RunMcpServerFor(context.Background(), os.Getenv("SEMIO_WORKSPACE_ROOT"), providers.McpClientGeneric, cli.DefaultCommandTimeout); err != nil { panic(err) } }
