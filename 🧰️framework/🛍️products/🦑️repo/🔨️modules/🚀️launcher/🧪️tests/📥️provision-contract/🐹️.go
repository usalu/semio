// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 📥️provision-contract is the Go subject of the provisioning case: it provisions a synthetic runtime archive from a loopback server and projects the integrity outcomes, the single download of concurrent starts, store order, cancellation, the rename retry schedule and the refusals.

// #endregion 🧲️Header

package adapter

import (
	"archive/zip"
	"bytes"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"net/http"
	"net/http/httptest"
	"os"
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

const (
	syntheticVersion = "9.9.9"
	receiptName      = ".toolchain.json"
	fixtureURI       = "shared://📥️provision-contract/🔣️.json"
)

type synthetic struct {
	server   *httptest.Server
	requests atomic.Int32
}

// 🐚️syntheticRuntime is the shell script that stands in for the runtime and answers its version.
func syntheticRuntime(version string) string {
	return "#!/bin/sh\necho " + version + "\n"
}

// 🗜️zipOf archives one executable member the way a runtime release does.
func zipOf(member, content string) ([]byte, error) {
	var buffer bytes.Buffer
	writer := zip.NewWriter(&buffer)
	header := &zip.FileHeader{Name: member, Method: zip.Deflate}
	header.SetMode(0o755)
	entry, err := writer.CreateHeader(header)
	if err != nil {
		return nil, err
	}
	if _, err := entry.Write([]byte(content)); err != nil {
		return nil, err
	}
	return buffer.Bytes(), writer.Close()
}

// 🌐️serveArchive serves the body, a refusal status or the handler on a loopback address and counts the requests.
func serveArchive(body []byte, status int, handler func(http.ResponseWriter, *http.Request)) *synthetic {
	fake := &synthetic{}
	fake.server = httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		fake.requests.Add(1)
		if handler != nil {
			handler(w, r)
			return
		}
		if status != http.StatusOK {
			http.Error(w, "no", status)
			return
		}
		_, _ = w.Write(body)
	}))
	return fake
}

// 🧹️scratch answers a short fresh directory and the function that removes it.
func scratch() (string, func(), error) {
	directory, err := os.MkdirTemp("", "lp-")
	return directory, func() { _ = os.RemoveAll(directory) }, err
}

func environment(values map[string]string) launcher.Environment {
	return func(name string) string { return values[name] }
}

// 📨️provisionRequest pins the synthetic archive as the only linux distribution of the registry's Bun and points the cache and the mirror at the scratch locations.
func provisionRequest(ctx *host.Context, archive []byte, fake *synthetic, cache string) (launcher.ProvisionRequest, func(), error) {
	registry, err := launcher.LoadRegistry(ctx.RepoRoot)
	if err != nil {
		return launcher.ProvisionRequest{}, nil, err
	}
	sum := sha256.Sum256(archive)
	rt := registry.Runtimes["bun"]
	rt.Version = syntheticVersion
	rt.Download.Member = "{stem}/{executable}"
	rt.Distributions = []launcher.Distribution{{Platform: "linux", Arch: "x64", Libc: "gnu", Archive: "bun-linux-x64.zip", Bytes: int64(len(archive)), Sha256: hex.EncodeToString(sum[:])}}
	rt.Executable.Unix, rt.Executable.Windows = "bun", "bun.exe"
	root, remove, err := scratch()
	if err != nil {
		return launcher.ProvisionRequest{}, nil, err
	}
	values := map[string]string{registry.Cache.Environment: cache}
	if fake != nil {
		values[registry.Cache.MirrorEnvironment] = fake.server.URL
	}
	return launcher.ProvisionRequest{Root: root, Name: "bun", Registry: registry, Runtime: rt, Platform: "linux", Arch: "x64", Env: environment(values)}, remove, nil
}

func loadFixture(ctx *host.Context, into any) error {
	raw, err := ctx.InputBytes(fixtureURI)
	if err != nil {
		return err
	}
	return json.Unmarshal(raw, into)
}

func withoutShell() (host.Outcome, bool) {
	if runtime.GOOS == "windows" {
		return host.Outcome{Projection: map[string]any{"ran": false, "reason": "the synthetic runtime is a shell script"}}, true
	}
	return host.Outcome{}, false
}

// ❌️failureOf reads the localizable failure out of an error.
func failureOf(err error) (launcher.Failure, bool) {
	var failure launcher.Failure
	return failure, errors.As(err, &failure)
}

func leftovers(cache string, stale func(string) bool) []string {
	entries, _ := os.ReadDir(filepath.Join(cache, "bun"))
	left := []string{}
	for _, entry := range entries {
		if stale(entry.Name()) {
			left = append(left, entry.Name())
		}
	}
	return left
}

// #endregion 🧰️Synthetic

// #region 🔖️Scenarios

// 🧬️mutated applies one named mutation of the vectors to the honest archive.
func mutated(archive []byte, mutation string) []byte {
	switch mutation {
	case "flip":
		copied := append([]byte{}, archive...)
		copied[len(copied)/2] ^= 0xff
		return copied
	case "truncate":
		return archive[:len(archive)-5]
	case "extend":
		return append(append([]byte{}, archive...), 0, 0, 0)
	}
	return archive
}

func integrityRow(ctx *host.Context, mutation string) (map[string]any, error) {
	member, content := "bun-linux-x64/bun", syntheticRuntime(syntheticVersion)
	if mutation == "member" {
		member = "bun-linux-x64/other"
	}
	if mutation == "version" {
		content = syntheticRuntime("0.0.1")
	}
	honest, err := zipOf(member, content)
	if err != nil {
		return nil, err
	}
	status := http.StatusOK
	if mutation == "missing" {
		status = http.StatusNotFound
	}
	fake := serveArchive(mutated(honest, mutation), status, nil)
	defer fake.server.Close()
	cache, remove, err := scratch()
	if err != nil {
		return nil, err
	}
	defer remove()
	request, removeRoot, err := provisionRequest(ctx, honest, fake, cache)
	if err != nil {
		return nil, err
	}
	defer removeRoot()
	install, err := request.Ensure(context.Background())
	if err == nil {
		return map[string]any{"outcome": "installed", "inCache": strings.HasPrefix(install.Executable, cache), "leftovers": []string{}}, nil
	}
	failure, ok := failureOf(err)
	if !ok {
		return nil, err
	}
	return map[string]any{"outcome": failure.ID, "what": failure.Values["what"], "leftovers": leftovers(cache, func(name string) bool { return !strings.HasPrefix(name, ".lock-") })}, nil
}

func integrityRefusesEachMutation(ctx *host.Context) (host.Outcome, error) {
	if outcome, skipped := withoutShell(); skipped {
		return outcome, nil
	}
	var vectors struct {
		Provisioning []struct{ Name, Mutation, Outcome, What string } `json:"provisioning"`
	}
	if err := loadFixture(ctx, &vectors); err != nil {
		return host.Outcome{}, err
	}
	rows := []map[string]any{}
	for _, vector := range vectors.Provisioning {
		row, err := integrityRow(ctx, vector.Mutation)
		if err != nil {
			return host.Outcome{}, fmt.Errorf("%s: %w", vector.Name, err)
		}
		if row["outcome"] != vector.Outcome || (vector.What != "" && row["what"] != vector.What) || len(row["leftovers"].([]string)) != 0 {
			return host.Outcome{}, fmt.Errorf("%s: got %v", vector.Name, row)
		}
		row["name"] = vector.Name
		rows = append(rows, row)
	}
	return host.Outcome{Projection: map[string]any{"rows": rows}}, nil
}

func concurrentStartsDownloadOnce(ctx *host.Context) (host.Outcome, error) {
	if outcome, skipped := withoutShell(); skipped {
		return outcome, nil
	}
	archive, err := zipOf("bun-linux-x64/bun", syntheticRuntime(syntheticVersion))
	if err != nil {
		return host.Outcome{}, err
	}
	fake := serveArchive(archive, http.StatusOK, nil)
	defer fake.server.Close()
	cache, remove, err := scratch()
	if err != nil {
		return host.Outcome{}, err
	}
	defer remove()
	results := make([]launcher.Install, 4)
	failures := make([]error, 4)
	var group sync.WaitGroup
	for index := range results {
		request, removeRoot, err := provisionRequest(ctx, archive, fake, cache)
		if err != nil {
			return host.Outcome{}, err
		}
		defer removeRoot()
		group.Add(1)
		go func() {
			defer group.Done()
			results[index], failures[index] = request.Ensure(context.Background())
		}()
	}
	group.Wait()
	for _, failure := range failures {
		if failure != nil {
			return host.Outcome{}, failure
		}
	}
	downloads := fake.requests.Load()
	same := true
	for _, result := range results {
		same = same && result.Executable == results[0].Executable && result.Executable != ""
	}
	fake.server.Close()
	again, removeAgain, err := provisionRequest(ctx, archive, fake, cache)
	if err != nil {
		return host.Outcome{}, err
	}
	defer removeAgain()
	install, present, err := again.Locate()
	if downloads != 1 || !same || !present || err != nil || install.Origin != "user-cache" {
		return host.Outcome{}, fmt.Errorf("downloads=%d same=%v present=%v origin=%s err=%v", downloads, same, present, install.Origin, err)
	}
	return host.Outcome{Projection: map[string]any{"downloads": downloads, "sameExecutable": same, "reuseWithoutNetwork": install.Origin}}, nil
}

func toolsPartitionWins(ctx *host.Context) (host.Outcome, error) {
	if outcome, skipped := withoutShell(); skipped {
		return outcome, nil
	}
	archive, err := zipOf("bun-linux-x64/bun", syntheticRuntime(syntheticVersion))
	if err != nil {
		return host.Outcome{}, err
	}
	fake := serveArchive(archive, http.StatusOK, nil)
	defer fake.server.Close()
	cache, remove, err := scratch()
	if err != nil {
		return host.Outcome{}, err
	}
	defer remove()
	request, removeRoot, err := provisionRequest(ctx, archive, fake, cache)
	if err != nil {
		return host.Outcome{}, err
	}
	defer removeRoot()
	row, _ := request.Runtime.Distribution(request.Platform, request.Arch, request.Musl)
	tools, _, err := request.StoreDirectories(row)
	if err != nil {
		return host.Outcome{}, err
	}
	if err := os.MkdirAll(tools, 0o755); err != nil {
		return host.Outcome{}, err
	}
	content := syntheticRuntime(syntheticVersion)
	if err := os.WriteFile(filepath.Join(tools, "bun"), []byte(content), 0o755); err != nil {
		return host.Outcome{}, err
	}
	if err := os.WriteFile(filepath.Join(tools, receiptName), []byte(`{"archive":"`+row.Sha256+`","executable":"ignored"}`), 0o644); err != nil {
		return host.Outcome{}, err
	}
	install, err := request.Ensure(context.Background())
	if err != nil || install.Origin != "tools-partition" || fake.requests.Load() != 0 {
		return host.Outcome{}, fmt.Errorf("%+v %v requests=%d", install, err, fake.requests.Load())
	}
	request.Runtime.Download.MaximumExtractedBytes = int64(len(content))
	_, atCeiling, err := request.Locate()
	if err != nil || !atCeiling {
		return host.Outcome{}, fmt.Errorf("runtime at the extraction ceiling: present=%v err=%v", atCeiling, err)
	}
	request.Runtime.Download.MaximumExtractedBytes--
	_, above, err := request.Locate()
	if err != nil || above {
		return host.Outcome{}, fmt.Errorf("oversized cached runtime: present=%v err=%v", above, err)
	}
	request.Runtime.Download.MaximumExtractedBytes++
	if err := os.WriteFile(filepath.Join(tools, receiptName), []byte(`{"archive":"0000"}`), 0o644); err != nil {
		return host.Outcome{}, err
	}
	_, foreign, _ := request.Locate()
	if foreign {
		return host.Outcome{}, errors.New("a receipt of another archive must not be trusted")
	}
	return host.Outcome{Projection: map[string]any{"origin": install.Origin, "downloads": fake.requests.Load(), "atCeiling": atCeiling, "aboveCeiling": above, "foreignReceiptTrusted": foreign}}, nil
}

func cancelledDownloadLeavesNothing(ctx *host.Context) (host.Outcome, error) {
	if outcome, skipped := withoutShell(); skipped {
		return outcome, nil
	}
	archive, err := zipOf("bun-linux-x64/bun", syntheticRuntime(syntheticVersion))
	if err != nil {
		return host.Outcome{}, err
	}
	started := make(chan struct{}, 1)
	fake := serveArchive(nil, 0, func(w http.ResponseWriter, r *http.Request) {
		_, _ = w.Write(archive[:10])
		w.(http.Flusher).Flush()
		started <- struct{}{}
		<-r.Context().Done()
	})
	defer fake.server.Close()
	cache, remove, err := scratch()
	if err != nil {
		return host.Outcome{}, err
	}
	defer remove()
	request, removeRoot, err := provisionRequest(ctx, archive, fake, cache)
	if err != nil {
		return host.Outcome{}, err
	}
	defer removeRoot()
	cancelling, cancel := context.WithCancel(context.Background())
	go func() { <-started; cancel() }()
	begin := time.Now()
	_, err = request.Ensure(cancelling)
	failure, ok := failureOf(err)
	promptly := time.Since(begin) <= 5*time.Second
	left := leftovers(cache, func(name string) bool { return strings.HasPrefix(name, ".prepare-") || len(name) == 64 })
	if !ok || failure.ID != "cancelled" || !promptly || len(left) != 0 {
		return host.Outcome{}, fmt.Errorf("%v after %s, left %v", err, time.Since(begin), left)
	}
	return host.Outcome{Projection: map[string]any{"outcome": failure.ID, "promptly": promptly, "leftovers": left}}, nil
}

func transientRenameIsRepeated(ctx *host.Context) (host.Outcome, error) {
	var vectors struct {
		RenameRetries []struct {
			ID       string   `json:"id"`
			Outcomes []string `json:"outcomes"`
			Calls    int      `json:"calls"`
			WaitsMs  []int64  `json:"waitsMs"`
			TotalMs  int64    `json:"totalMs"`
			Result   string   `json:"result"`
		} `json:"renameRetries"`
	}
	if err := loadFixture(ctx, &vectors); err != nil {
		return host.Outcome{}, err
	}
	busy, other := errors.New("busy"), errors.New("other")
	rows := []map[string]any{}
	for _, vector := range vectors.RenameRetries {
		calls := 0
		waits := []int64{}
		rename := func(string, string) error {
			calls++
			if calls <= len(vector.Outcomes) {
				switch vector.Outcomes[calls-1] {
				case "busy":
					return busy
				case "other":
					return other
				}
				return nil
			}
			return busy
		}
		err := launcher.RenameRetrying(rename, func(err error) bool { return errors.Is(err, busy) }, func(wait time.Duration) { waits = append(waits, wait.Milliseconds()) }, "staging", "final")
		result := "landed"
		if errors.Is(err, busy) {
			result = "busy"
		} else if errors.Is(err, other) {
			result = "other"
		}
		var total int64
		for _, wait := range waits {
			total += wait
		}
		if calls != vector.Calls || result != vector.Result || total != vector.TotalMs || fmt.Sprint(waits) != fmt.Sprint(vector.WaitsMs) {
			return host.Outcome{}, fmt.Errorf("%s: calls=%d waits=%v result=%s", vector.ID, calls, waits, result)
		}
		rows = append(rows, map[string]any{"id": vector.ID, "calls": calls, "waitsMs": waits, "totalMs": total, "result": result})
	}
	neverTransient := !launcher.RenameTransient(os.ErrNotExist) && !launcher.RenameTransient(nil)
	if !neverTransient {
		return host.Outcome{}, errors.New("a missing file or no error is never transient")
	}
	return host.Outcome{Projection: map[string]any{"rows": rows, "missingFileIsTransient": !neverTransient}}, nil
}

func hostileSourcesAreRefused(ctx *host.Context) (host.Outcome, error) {
	archive, err := zipOf("bun-linux-x64/bun", syntheticRuntime(syntheticVersion))
	if err != nil {
		return host.Outcome{}, err
	}
	fake := serveArchive(archive, http.StatusOK, nil)
	defer fake.server.Close()
	cache, remove, err := scratch()
	if err != nil {
		return host.Outcome{}, err
	}
	defer remove()
	request, removeRoot, err := provisionRequest(ctx, archive, fake, cache)
	if err != nil {
		return host.Outcome{}, err
	}
	defer removeRoot()
	registry := request.Registry
	request.Env = environment(map[string]string{registry.Cache.Environment: cache, registry.Cache.MirrorEnvironment: "http://example.com/mirror"})
	_, plain := request.Ensure(context.Background())
	request.Env = environment(map[string]string{registry.Cache.Environment: filepath.Join(cache, strings.Repeat("d", 260))})
	_, long := request.Ensure(context.Background())
	request.Platform = "freebsd"
	_, _, unsupported := request.Locate()
	outcomes := map[string]string{}
	for id, err := range map[string]error{"plain-http-mirror": plain, "cache-path-too-long": long, "unsupported-host": unsupported} {
		failure, ok := failureOf(err)
		if !ok {
			return host.Outcome{}, fmt.Errorf("%s: %v", id, err)
		}
		outcomes[id] = failure.ID
	}
	var vectors struct {
		Refusals []struct{ ID, Outcome string } `json:"refusals"`
	}
	if err := loadFixture(ctx, &vectors); err != nil {
		return host.Outcome{}, err
	}
	rows := []map[string]any{}
	for _, vector := range vectors.Refusals {
		if outcomes[vector.ID] != vector.Outcome {
			return host.Outcome{}, fmt.Errorf("%s: %s, want %s", vector.ID, outcomes[vector.ID], vector.Outcome)
		}
		rows = append(rows, map[string]any{"id": vector.ID, "outcome": outcomes[vector.ID]})
	}
	return host.Outcome{Projection: map[string]any{"rows": rows, "downloads": fake.requests.Load()}}, nil
}

// #endregion 🔖️Scenarios

// #region 🔖️Registration

// 🌉️Adapter is the registration entry point the generated host calls.
func Adapter() *host.Adapter {
	return host.NewAdapter("go").
		Subject("integrity-refuses-each-mutation", integrityRefusesEachMutation).
		Subject("concurrent-starts-download-once", concurrentStartsDownloadOnce).
		Subject("tools-partition-wins", toolsPartitionWins).
		Subject("cancelled-download-leaves-nothing", cancelledDownloadLeavesNothing).
		Subject("transient-rename-is-repeated", transientRenameIsRepeated).
		Subject("hostile-sources-are-refused", hostileSourcesAreRefused)
}

// #endregion 🔖️Registration
