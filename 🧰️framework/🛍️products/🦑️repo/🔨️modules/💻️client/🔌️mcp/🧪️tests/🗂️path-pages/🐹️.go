package main

import (
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	client "github.com/usalu/semio/repo/cli"
	sandbox "github.com/usalu/semio/repo/workspace/sandbox"
)

func TestPathPagesFollowSharedInventoryVectors(t *testing.T) {
	raw, err := os.ReadFile(sandbox.OriginPath("..", "..", "🔌️mcp", "🧪️tests", "🧫️fixtures", "🗂️path-page.json"))
	if err != nil {
		t.Fatal(err)
	}
	var fixture struct {
		Files  []string
		Ignore []string
		Pages  []struct {
			URI   string
			Paths []string
		}
		Invalid []struct{ URI, Message string }
	}
	if err := json.Unmarshal(raw, &fixture); err != nil {
		t.Fatal(err)
	}
	root, err := filepath.EvalSymlinks(t.TempDir())
	if err != nil {
		t.Fatal(err)
	}
	for _, path := range fixture.Files {
		file := filepath.Join(root, filepath.FromSlash(path))
		if err := os.MkdirAll(filepath.Dir(file), 0700); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(file, nil, 0600); err != nil {
			t.Fatal(err)
		}
	}
	if err := os.WriteFile(filepath.Join(root, ".gitignore"), []byte(strings.Join(fixture.Ignore, "\n")+"\n"), 0600); err != nil {
		t.Fatal(err)
	}
	for _, row := range fixture.Invalid {
		_, err := parseInventoryPage(row.URI, filepath.ToSlash(root))
		if strings.Contains(row.URI, "alias") || strings.Contains(row.URI, "missing") {
			continue
		}
		var refusal *HandlerError
		if !errors.As(err, &refusal) || refusal.Code != CodeInvalidParams || refusal.Message != row.Message {
			t.Fatalf("%s: %v", row.URI, err)
		}
	}
	for _, row := range fixture.Pages {
		uri := row.URI
		paths := []string{}
		for range len(row.Paths) + 1 {
			page, err := parseInventoryPage(uri, filepath.ToSlash(root))
			if err != nil {
				t.Fatal(err)
			}
			items := make([]client.McpInventoryItem, 0, page.limit+1)
			if err := client.VisitMcpInventory(root, page.directory, page.after, page.collection == "folders",
				func() bool { return true }, func(item client.McpInventoryItem) bool {
					items = append(items, item)
					return len(items) <= page.limit
				}); err != nil {
				t.Fatal(err)
			}
			document, err := page.render(items, 65536)
			if err != nil {
				t.Fatal(err)
			}
			var result struct {
				Items      []client.McpInventoryItem
				NextCursor string
			}
			if err := json.Unmarshal([]byte(document), &result); err != nil {
				t.Fatal(err)
			}
			for _, item := range result.Items {
				paths = append(paths, item.Path)
			}
			if result.NextCursor == "" {
				break
			}
			uri = row.URI + "&cursor=" + result.NextCursor
		}
		if !reflect.DeepEqual(paths, row.Paths) {
			t.Fatalf("%s: %v, want %v", row.URI, paths, row.Paths)
		}
	}
}
