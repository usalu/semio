// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 🪟️windows-contract is the Go subject of the Windows host case: the job that ends the runtime with the launcher, the layout of its limit block, the worktree name, the account check and busy wait of the service pipe and the transient rename refusals; on a host that is not Windows each scenario answers what it could not exercise as data.

// #endregion 🧲️Header

package adapter

import (
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strconv"
	"strings"
	"syscall"
	"time"

	launcher "github.com/usalu/semio/repo/launcher"
	host "semio.tech/repo/test"
)

// #region 🧰️Helpers

const (
	helperRole = "SEMIO_LAUNCHER_WINDOWS_HELPER"
	helperPid  = "SEMIO_LAUNCHER_WINDOWS_PID"
	fixtureURI = "shared://🪟️windows-contract/🔣️.json"
)

// 🧪️init lets this executable play the launcher (it runs the sleeper through RunChild) or the sleeper (it writes its pid, then sleeps) when it is started with a role.
func init() {
	switch os.Getenv(helperRole) {
	case "launcher":
		self, _ := os.Executable()
		_ = launcher.RunChild(self, []string{self}, append(os.Environ(), helperRole+"=sleeper"))
		os.Exit(0)
	case "sleeper":
		_ = os.WriteFile(os.Getenv(helperPid), []byte(strconv.Itoa(os.Getpid())), 0o644)
		time.Sleep(60 * time.Second)
		os.Exit(0)
	}
}

func windowsHost() bool { return runtime.GOOS == "windows" }

// 📐️windowsVectors are the documented values of the Win32 structures, error codes and waits.
type windowsVectors struct {
	JobLayout struct {
		Size                     uintptr `json:"size"`
		LimitFlagsOffset         uintptr `json:"limitFlagsOffset"`
		IoCountersOffset         uintptr `json:"ioCountersOffset"`
		ProcessMemoryLimitOffset uintptr `json:"processMemoryLimitOffset"`
	} `json:"jobLayout"`
	RenameErrors []struct {
		Errno            int  `json:"errno"`
		WindowsTransient bool `json:"windowsTransient"`
	} `json:"renameErrors"`
	Pipe struct {
		BusyWaitMinimumMs int64 `json:"busyWaitMinimumMs"`
	} `json:"pipe"`
}

func vectors(ctx *host.Context) (windowsVectors, error) {
	var decoded windowsVectors
	raw, err := ctx.InputBytes(fixtureURI)
	if err != nil {
		return decoded, err
	}
	return decoded, json.Unmarshal(raw, &decoded)
}

// 🔎️alive asks the operating system whether a process still runs.
func alive(pid int) bool {
	output, err := exec.Command("tasklist", "/FI", "PID eq "+strconv.Itoa(pid), "/FO", "CSV", "/NH").Output()
	return err == nil && strings.Contains(string(output), `"`+strconv.Itoa(pid)+`"`)
}

// #endregion 🧰️Helpers

// #region 🔖️Scenarios

func runtimeEndsWithLauncher(ctx *host.Context) (host.Outcome, error) {
	if !windowsHost() {
		return host.Outcome{Projection: map[string]any{"windowsHost": false, "runtimeStarted": false, "runtimeOutlivedLauncher": false}}, nil
	}
	directory, err := os.MkdirTemp("", "lw-")
	if err != nil {
		return host.Outcome{}, err
	}
	defer os.RemoveAll(directory)
	self, err := os.Executable()
	if err != nil {
		return host.Outcome{}, err
	}
	pidFile := filepath.Join(directory, "pid")
	command := exec.Command(self)
	command.Env = append(os.Environ(), helperRole+"=launcher", helperPid+"="+pidFile)
	if err := command.Start(); err != nil {
		return host.Outcome{}, err
	}
	sleeper := 0
	for deadline := time.Now().Add(30 * time.Second); sleeper == 0 && time.Now().Before(deadline); time.Sleep(50 * time.Millisecond) {
		raw, _ := os.ReadFile(pidFile)
		sleeper, _ = strconv.Atoi(strings.TrimSpace(string(raw)))
	}
	if sleeper == 0 || !alive(sleeper) {
		_ = command.Process.Kill()
		return host.Outcome{}, errors.New("the runtime did not start")
	}
	_ = command.Process.Kill()
	_ = command.Wait()
	for deadline := time.Now().Add(5 * time.Second); alive(sleeper) && time.Now().Before(deadline); time.Sleep(50 * time.Millisecond) {
	}
	outlived := alive(sleeper)
	if outlived {
		if process, err := os.FindProcess(sleeper); err == nil {
			_ = process.Kill()
		}
		return host.Outcome{}, errors.New("the runtime outlived the terminated launcher")
	}
	return host.Outcome{Projection: map[string]any{"windowsHost": true, "runtimeStarted": true, "runtimeOutlivedLauncher": outlived}}, nil
}

func jobLimitLayout(ctx *host.Context) (host.Outcome, error) {
	documented, err := vectors(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	layout := launcher.JobLayout()
	want := []uintptr{documented.JobLayout.Size, documented.JobLayout.LimitFlagsOffset, documented.JobLayout.IoCountersOffset, documented.JobLayout.ProcessMemoryLimitOffset}
	if !windowsHost() {
		return host.Outcome{Projection: map[string]any{"windowsHost": false, "observed": layout, "documented": want}}, nil
	}
	if fmt.Sprint(layout) != fmt.Sprint(want) {
		return host.Outcome{}, fmt.Errorf("layout %v, documented %v", layout, want)
	}
	return host.Outcome{Projection: map[string]any{"windowsHost": true, "observed": layout, "documented": want}}, nil
}

func worktreeHasOneName(ctx *host.Context) (host.Outcome, error) {
	base, err := os.MkdirTemp("", "lr-")
	if err != nil {
		return host.Outcome{}, err
	}
	defer os.RemoveAll(base)
	directory := filepath.Join(base, "Mixed Case Root")
	if err := os.Mkdir(directory, 0o755); err != nil {
		return host.Outcome{}, err
	}
	want := launcher.CanonicalRoot(directory)
	variant := strings.ToLower(directory[:1]) + strings.ToUpper(directory[1:])
	if !windowsHost() {
		variant = filepath.Join(base, "link")
		if err := os.Symlink(directory, variant); err != nil {
			return host.Outcome{}, err
		}
	}
	if got := launcher.CanonicalRoot(variant); got != want {
		return host.Outcome{}, fmt.Errorf("variant %s: %s, want %s", variant, got, want)
	}
	bunChecked, bunAgrees := false, false
	if bun, err := exec.LookPath("bun"); err == nil {
		output, err := exec.Command(bun, "-e", "process.stdout.write(require('node:fs').realpathSync.native(process.argv[1]))", variant).Output()
		bunChecked, bunAgrees = true, err == nil && string(output) == want
		if !bunAgrees {
			return host.Outcome{}, fmt.Errorf("bun realpathSync.native(%s) = %q (%v), launcher %q", variant, output, err, want)
		}
	}
	return host.Outcome{Projection: map[string]any{"windowsHost": windowsHost(), "variantNamedLikeDirectory": true, "baseName": filepath.Base(want), "runtimeChecked": bunChecked, "runtimeAgrees": bunAgrees || !bunChecked}}, nil
}

func onlyTheOwnAccountServesThePipe(ctx *host.Context) (host.Outcome, error) {
	documented, err := vectors(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	if !windowsHost() {
		return host.Outcome{Projection: map[string]any{"windowsHost": false, "ownPipeKept": false, "ownerIsCaller": false, "busyRefused": false, "busyWaitedLongEnough": false}}, nil
	}
	name := `semio-repo-test-` + strconv.Itoa(os.Getpid())
	server := exec.Command("powershell.exe", "-NoProfile", "-NonInteractive", "-Command", "$s = New-Object System.IO.Pipes.NamedPipeServerStream('"+name+"', [System.IO.Pipes.PipeDirection]::InOut, 1); Start-Sleep -Seconds 60")
	if err := server.Start(); err != nil {
		return host.Outcome{}, err
	}
	defer func() { _ = server.Process.Kill(); _ = server.Wait() }()
	var report launcher.PipeReport
	for deadline := time.Now().Add(30 * time.Second); time.Now().Before(deadline); time.Sleep(250 * time.Millisecond) {
		if report, err = launcher.ResidentPipeProbe(`\\.\pipe\` + name); err == nil {
			break
		}
	}
	if err != nil {
		return host.Outcome{}, err
	}
	waited := report.BusyWaited.Milliseconds() >= documented.Pipe.BusyWaitMinimumMs
	if !report.OwnerKept || !report.OwnerIsCaller || !report.BusyRefused || !waited {
		return host.Outcome{}, fmt.Errorf("%+v", report)
	}
	return host.Outcome{Projection: map[string]any{"windowsHost": true, "ownPipeKept": report.OwnerKept, "ownerIsCaller": report.OwnerIsCaller, "busyRefused": report.BusyRefused, "busyWaitedLongEnough": waited}}, nil
}

func scannerHoldIsTransient(ctx *host.Context) (host.Outcome, error) {
	documented, err := vectors(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	rows := []map[string]any{}
	for _, row := range documented.RenameErrors {
		got := launcher.RenameTransient(&os.LinkError{Op: "rename", Err: syscall.Errno(row.Errno)})
		want := windowsHost() && row.WindowsTransient
		if got != want {
			return host.Outcome{}, fmt.Errorf("errno %d: %v, want %v", row.Errno, got, want)
		}
		rows = append(rows, map[string]any{"errno": row.Errno, "transient": got})
	}
	return host.Outcome{Projection: map[string]any{"windowsHost": windowsHost(), "rows": rows}}, nil
}

// #endregion 🔖️Scenarios

// #region 🔖️Registration

// 🌉️Adapter is the registration entry point the generated host calls.
func Adapter() *host.Adapter {
	return host.NewAdapter("go").
		Subject("runtime-ends-with-launcher", runtimeEndsWithLauncher).
		Subject("job-limit-layout", jobLimitLayout).
		Subject("worktree-has-one-name", worktreeHasOneName).
		Subject("only-the-own-account-serves-the-pipe", onlyTheOwnAccountServesThePipe).
		Subject("scanner-hold-is-transient", scannerHoldIsTransient)
}

// #endregion 🔖️Registration
