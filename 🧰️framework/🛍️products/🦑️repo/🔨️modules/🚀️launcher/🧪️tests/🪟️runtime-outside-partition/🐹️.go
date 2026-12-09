// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 🪟️runtime-outside-partition is the Go subject of the outside partition case: it provisions a synthetic installed runtime for the platform win32 and projects the store order, the adoption into the user cache, the race of peers, a refused adoption and, on a Windows host, the pin of a running image.

// #endregion 🧲️Header

package adapter

import (
	"bytes"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"fmt"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"sync"
	"sync/atomic"
	"time"

	launcher "github.com/usalu/semio/repo/launcher"
	host "semio.tech/repo/test"
)

// #region 🧰️Synthetic

const receiptName = ".toolchain.json"

// 🌐️counted is a loopback server that counts the requests it is asked; adoption must never ask it.
type counted struct {
	server   *httptest.Server
	requests atomic.Int32
}

func serveCounted() *counted {
	fake := &counted{}
	fake.server = httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		fake.requests.Add(1)
		http.Error(w, "no", http.StatusNotFound)
	}))
	return fake
}

func scratch() (string, func(), error) {
	directory, err := os.MkdirTemp("", "lo-")
	return directory, func() { _ = os.RemoveAll(directory) }, err
}

func environment(values map[string]string) launcher.Environment {
	return func(name string) string { return values[name] }
}

// 📨️windowsRequest pins one win32 distribution of the registry's Bun to a synthetic archive and points the cache and the mirror at scratch locations.
func windowsRequest(ctx *host.Context, cache string, fake *counted) (launcher.ProvisionRequest, launcher.Distribution, func(), error) {
	registry, err := launcher.LoadRegistry(ctx.RepoRoot)
	if err != nil {
		return launcher.ProvisionRequest{}, launcher.Distribution{}, nil, err
	}
	archive := []byte("synthetic archive of the outside partition case")
	sum := sha256.Sum256(archive)
	rt := registry.Runtimes["bun"]
	rt.Executable.Unix, rt.Executable.Windows = "bun", "bun.exe"
	row := launcher.Distribution{Platform: "win32", Arch: "x64", Libc: "any", Archive: "bun-windows-x64.zip", Bytes: int64(len(archive)), Sha256: hex.EncodeToString(sum[:])}
	rt.Distributions = []launcher.Distribution{row}
	root, remove, err := scratch()
	if err != nil {
		return launcher.ProvisionRequest{}, row, nil, err
	}
	values := map[string]string{registry.Cache.Environment: cache, registry.Cache.MirrorEnvironment: fake.server.URL}
	return launcher.ProvisionRequest{Root: root, Name: "bun", Registry: registry, Runtime: rt, Platform: "win32", Arch: "x64", Env: environment(values)}, row, remove, nil
}

// 📦️install lays an installed runtime and its receipt into a store directory.
func install(request launcher.ProvisionRequest, directory string, row launcher.Distribution, content string) error {
	if err := os.MkdirAll(directory, 0o755); err != nil {
		return err
	}
	if err := os.WriteFile(filepath.Join(directory, request.Runtime.ExecutableName()), []byte(content), 0o755); err != nil {
		return err
	}
	return os.WriteFile(filepath.Join(directory, receiptName), []byte(`{"archive":"`+row.Sha256+`"}`), 0o644)
}

func stagingLeftovers(directory string) []string {
	entries, _ := os.ReadDir(directory)
	left := []string{}
	for _, entry := range entries {
		if strings.HasPrefix(entry.Name(), ".prepare-") {
			left = append(left, entry.Name())
		}
	}
	return left
}

// #endregion 🧰️Synthetic

// #region 🔖️Scenarios

func userCacheWinsOnWindows(ctx *host.Context) (host.Outcome, error) {
	cache, removeCache, err := scratch()
	if err != nil {
		return host.Outcome{}, err
	}
	defer removeCache()
	fake := serveCounted()
	defer fake.server.Close()
	request, row, remove, err := windowsRequest(ctx, cache, fake)
	if err != nil {
		return host.Outcome{}, err
	}
	defer remove()
	tools, user, err := request.StoreDirectories(row)
	if err != nil {
		return host.Outcome{}, err
	}
	if err := install(request, tools, row, "tools"); err != nil {
		return host.Outcome{}, err
	}
	if err := install(request, user, row, "user"); err != nil {
		return host.Outcome{}, err
	}
	windows, present, err := request.Locate()
	if err != nil || !present || windows.Origin != "user-cache" {
		return host.Outcome{}, fmt.Errorf("%+v %v %v", windows, present, err)
	}
	request.Platform = "linux"
	request.Runtime.Distributions[0].Platform = "linux"
	other, present, _ := request.Locate()
	if !present || other.Origin != "tools-partition" {
		return host.Outcome{}, fmt.Errorf("other platforms keep the tools partition first: %+v", other)
	}
	return host.Outcome{Projection: map[string]any{"win32": windows.Origin, "linux": other.Origin}}, nil
}

func toolsCopyIsAdoptedOnce(ctx *host.Context) (host.Outcome, error) {
	cache, removeCache, err := scratch()
	if err != nil {
		return host.Outcome{}, err
	}
	defer removeCache()
	fake := serveCounted()
	defer fake.server.Close()
	request, row, remove, err := windowsRequest(ctx, cache, fake)
	if err != nil {
		return host.Outcome{}, err
	}
	defer remove()
	tools, user, _ := request.StoreDirectories(row)
	if err := install(request, tools, row, "payload "+strings.Repeat("x", 1<<16)); err != nil {
		return host.Outcome{}, err
	}
	name := request.Runtime.ExecutableName()
	first, err := request.Ensure(context.Background())
	if err != nil || first.Origin != "user-cache" || first.Directory != user || first.Executable != filepath.Join(user, name) || fake.requests.Load() != 0 {
		return host.Outcome{}, fmt.Errorf("%+v %v requests=%d", first, err, fake.requests.Load())
	}
	want, _ := os.ReadFile(filepath.Join(tools, name))
	got, _ := os.ReadFile(first.Executable)
	if !bytes.Equal(want, got) || !request.Verified(user) || !request.Verified(tools) {
		return host.Outcome{}, errors.New("the copy must be byte-equal and both installs valid")
	}
	info, err := os.Stat(first.Executable)
	if err != nil || (runtime.GOOS != "windows" && info.Mode().Perm()&0o100 == 0) {
		return host.Outcome{}, fmt.Errorf("copy must stay executable: %v %v", info, err)
	}
	time.Sleep(20 * time.Millisecond)
	second, err := request.Ensure(context.Background())
	after, _ := os.Stat(first.Executable)
	if err != nil || second.Origin != "user-cache" || !info.ModTime().Equal(after.ModTime()) {
		return host.Outcome{}, fmt.Errorf("a second start must reuse the copy: %+v %v", second, err)
	}
	return host.Outcome{Projection: map[string]any{"firstOrigin": first.Origin, "downloads": fake.requests.Load(), "byteEqual": true, "bothValid": true, "secondOrigin": second.Origin, "copyUnchanged": true}}, nil
}

func adoptionIsRaceFree(ctx *host.Context) (host.Outcome, error) {
	cache, removeCache, err := scratch()
	if err != nil {
		return host.Outcome{}, err
	}
	defer removeCache()
	fake := serveCounted()
	defer fake.server.Close()
	request, row, remove, err := windowsRequest(ctx, cache, fake)
	if err != nil {
		return host.Outcome{}, err
	}
	defer remove()
	tools, user, _ := request.StoreDirectories(row)
	if err := install(request, tools, row, strings.Repeat("y", 1<<20)); err != nil {
		return host.Outcome{}, err
	}
	var group sync.WaitGroup
	failures := make(chan string, 16)
	for i := 0; i < 16; i++ {
		group.Add(1)
		go func() {
			defer group.Done()
			if found, err := request.Ensure(context.Background()); err != nil || found.Origin != "user-cache" {
				failures <- fmt.Sprintf("adopt: %s %v", found.Origin, err)
			}
		}()
	}
	group.Wait()
	close(failures)
	for failure := range failures {
		return host.Outcome{}, errors.New(failure)
	}
	left := stagingLeftovers(filepath.Dir(user))
	if len(left) != 0 || !request.Verified(user) || fake.requests.Load() != 0 {
		return host.Outcome{}, fmt.Errorf("left %v valid=%v requests=%d", left, request.Verified(user), fake.requests.Load())
	}
	return host.Outcome{Projection: map[string]any{"peers": 16, "refused": 0, "validCopies": 1, "stagingLeftovers": left, "downloads": fake.requests.Load()}}, nil
}

func refusedAdoptionKeepsTheToolsCopy(ctx *host.Context) (host.Outcome, error) {
	blockerDirectory, removeBlocker, err := scratch()
	if err != nil {
		return host.Outcome{}, err
	}
	defer removeBlocker()
	blocker := filepath.Join(blockerDirectory, "file")
	if err := os.WriteFile(blocker, []byte("not a directory"), 0o644); err != nil {
		return host.Outcome{}, err
	}
	fake := serveCounted()
	defer fake.server.Close()
	request, row, remove, err := windowsRequest(ctx, filepath.Join(blocker, "cache"), fake)
	if err != nil {
		return host.Outcome{}, err
	}
	defer remove()
	tools, _, _ := request.StoreDirectories(row)
	if err := install(request, tools, row, "payload"); err != nil {
		return host.Outcome{}, err
	}
	found, err := request.Ensure(context.Background())
	if err != nil || found.Origin != "tools-partition" {
		return host.Outcome{}, fmt.Errorf("%+v %v", found, err)
	}
	return host.Outcome{Projection: map[string]any{"origin": found.Origin, "failed": false}}, nil
}

func runningImagePinsItsDirectory(ctx *host.Context) (host.Outcome, error) {
	if runtime.GOOS != "windows" {
		return host.Outcome{Projection: map[string]any{"windowsHost": false, "pinned": false, "adoptedCopyFree": false}}, nil
	}
	ping, err := exec.LookPath("ping.exe")
	if err != nil {
		return host.Outcome{}, err
	}
	image, err := os.ReadFile(ping)
	if err != nil {
		return host.Outcome{}, err
	}
	cache, removeCache, err := scratch()
	if err != nil {
		return host.Outcome{}, err
	}
	defer removeCache()
	fake := serveCounted()
	defer fake.server.Close()
	request, row, remove, err := windowsRequest(ctx, cache, fake)
	if err != nil {
		return host.Outcome{}, err
	}
	defer remove()
	request.Runtime.Download.MaximumExtractedBytes = int64(len(image)) + 1
	tools, _, _ := request.StoreDirectories(row)
	if err := install(request, tools, row, string(image)); err != nil {
		return host.Outcome{}, err
	}
	start := func(executable string) (*exec.Cmd, error) {
		command := exec.Command(executable, "-n", "30", "127.0.0.1")
		if err := command.Start(); err != nil {
			return nil, err
		}
		time.Sleep(500 * time.Millisecond)
		return command, nil
	}
	pinned, err := start(filepath.Join(tools, request.Runtime.ExecutableName()))
	if err != nil {
		return host.Outcome{}, err
	}
	moved := tools + "-moved"
	if err := os.Rename(tools, moved); err == nil {
		_ = os.Rename(moved, tools)
		_ = pinned.Process.Kill()
		return host.Outcome{}, errors.New("renaming a directory that holds a running image must fail on Windows")
	}
	_ = pinned.Process.Kill()
	_, _ = pinned.Process.Wait()
	adopted, err := request.Ensure(context.Background())
	if err != nil || adopted.Origin != "user-cache" {
		return host.Outcome{}, fmt.Errorf("%+v %v", adopted, err)
	}
	running, err := start(adopted.Executable)
	if err != nil {
		return host.Outcome{}, err
	}
	defer func() { _ = running.Process.Kill(); _, _ = running.Process.Wait() }()
	if err := os.Rename(tools, moved); err != nil {
		return host.Outcome{}, fmt.Errorf("the tools partition must be free to move while the adopted copy runs: %v", err)
	}
	return host.Outcome{Projection: map[string]any{"windowsHost": true, "pinned": true, "adoptedCopyFree": true}}, nil
}

// #endregion 🔖️Scenarios

// #region 🔖️Registration

// 🌉️Adapter is the registration entry point the generated host calls.
func Adapter() *host.Adapter {
	return host.NewAdapter("go").
		Subject("user-cache-wins-on-windows", userCacheWinsOnWindows).
		Subject("tools-copy-is-adopted-once", toolsCopyIsAdoptedOnce).
		Subject("adoption-is-race-free", adoptionIsRaceFree).
		Subject("refused-adoption-keeps-the-tools-copy", refusedAdoptionKeepsTheToolsCopy).
		Subject("running-image-pins-its-directory", runningImagePinsItsDirectory)
}

// #endregion 🔖️Registration
