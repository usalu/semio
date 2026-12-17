// 🧪️ Checks the registered Go scanner's reported call positions against go/ast and go/parser.
package main

import (
	"encoding/json"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
)

type fixture struct {
	ID   string
	Path string
	Text string
}

type site struct {
	Line   int
	Callee string
}

type capture struct {
	Go []struct {
		ID    string
		Sites []site
	}
}

func load(path string, value any) {
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	if err = json.Unmarshal(data, value); err != nil {
		panic(err)
	}
}

func selectorName(expression ast.Expr) string {
	switch value := expression.(type) {
	case *ast.Ident:
		return value.Name
	case *ast.SelectorExpr:
		return value.Sel.Name
	default:
		return ""
	}
}

func calls(row fixture) map[site]bool {
	files := token.NewFileSet()
	file, err := parser.ParseFile(files, row.Path, row.Text, parser.SkipObjectResolution)
	if err != nil {
		panic(err)
	}
	found := make(map[site]bool)
	ast.Inspect(file, func(node ast.Node) bool {
		call, ok := node.(*ast.CallExpr)
		if !ok {
			return true
		}
		callee, ok := call.Fun.(*ast.SelectorExpr)
		if !ok || selectorName(callee.X) != "exec" {
			return true
		}
		var index int
		switch callee.Sel.Name {
		case "Command":
		case "CommandContext":
			index = 1
		default:
			return true
		}
		if index >= len(call.Args) {
			return true
		}
		switch call.Args[index].(type) {
		case *ast.BasicLit, *ast.Ident, *ast.SelectorExpr:
			found[site{files.Position(callee.Sel.Pos()).Line, "exec." + callee.Sel.Name}] = true
		}
		return true
	})
	return found
}

func main() {
	var fixtures []fixture
	var observations capture
	load(os.Args[1], &fixtures)
	load(os.Args[2], &observations)
	if len(fixtures) != len(observations.Go) {
		panic("fixture and capture sizes differ")
	}
	count := 0
	for index, row := range fixtures {
		expected := observations.Go[index]
		if expected.ID != row.ID {
			panic("fixture and capture ids differ")
		}
		found := calls(row)
		for _, site := range expected.Sites {
			if !found[site] {
				panic(fmt.Sprintf("%s:%d: Go parser did not find %s", row.Path, site.Line, site.Callee))
			}
			count++
		}
	}
	fmt.Printf("%d registered Go sites matched the independent AST oracle\n", count)
}
