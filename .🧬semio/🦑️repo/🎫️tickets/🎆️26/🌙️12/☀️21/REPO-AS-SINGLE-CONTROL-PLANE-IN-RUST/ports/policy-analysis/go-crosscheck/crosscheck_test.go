package statutes

import (
	"bufio"
	"fmt"
	"os"
	"strings"
	"testing"

	"github.com/usalu/semio/repo/workspace"
)

// 🪞️TestCrossCheck writes what the Go detectors report over the checkout named by SEMIO_CROSS_ROOT.
func TestCrossCheck(t *testing.T) {
	root, target := os.Getenv("SEMIO_CROSS_ROOT"), os.Getenv("SEMIO_CROSS_OUT")
	if root == "" || target == "" {
		t.Skip("SEMIO_CROSS_ROOT and SEMIO_CROSS_OUT name the checkout and the report")
	}
	workspace.SetRootDir(root)
	out, err := os.Create(target)
	if err != nil {
		t.Fatal(err)
	}
	defer out.Close()
	writer := bufio.NewWriter(out)
	defer writer.Flush()
	ctx := NewPolicyContext(workspace.Scope{Kind: workspace.ScopeRepo}, nil)
	ctx.RootDir = root
	entries, generic, err := pathEmojiInventory(ctx)
	if err != nil {
		t.Fatal(err)
	}
	for _, finding := range pathEmojiStatuteFindings(entries, generic) {
		fmt.Fprintf(writer, "%s\t%s\t0\n", finding.Kind, finding.Path)
	}
	files := []string{}
	for _, entry := range entries {
		if entry.NodeKind == "file" {
			files = append(files, entry.Path)
		}
	}
	code := []string{}
	for _, file := range files {
		switch file[strings.LastIndex(file, ".")+1:] {
		case "ts", "tsx", "js", "jsx", "mjs", "cjs", "py", "cs", "go", "rs":
			code = append(code, file)
		}
	}
	boundary := NewPolicyContextWithFiles(workspace.Scope{Kind: workspace.ScopeRepo}, nil, code)
	boundary.RootDir = root
	for _, breach := range append(dependencyBoundaryPolicy(boundary), emojiPolicy(boundary)...) {
		fmt.Fprintf(writer, "%s\t%s\t%d\n", breach.Kind, strings.SplitN(breach.Scope, ":", 2)[0], breach.Line)
	}
	system := NewPolicyContextWithFiles(workspace.Scope{Kind: workspace.ScopeRepo}, nil, files)
	system.RootDir = root
	for _, breach := range SystemPolicy(system) {
		fmt.Fprintf(writer, "%s\t%s\t%d\n", breach.Kind, breach.Scope, breach.Line)
	}
}
