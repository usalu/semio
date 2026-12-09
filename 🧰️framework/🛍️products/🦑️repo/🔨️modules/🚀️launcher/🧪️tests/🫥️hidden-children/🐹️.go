// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 🫥️hidden-children is the Go subject of the hidden children case: it prepares a captured helper and a console sharing runtime like the launcher does and projects the process attributes the platform gives them.

// #endregion 🧲️Header

package adapter

import (
	"encoding/json"
	"fmt"
	"os/exec"
	"runtime"

	launcher "github.com/usalu/semio/repo/launcher"
	host "semio.tech/repo/test"
)

// #region 🔖️Scenarios

func noWindowFlag(ctx *host.Context) (uint32, error) {
	raw, err := ctx.InputBytes("shared://🫥️hidden-children/🔣️.json")
	if err != nil {
		return 0, err
	}
	var vectors struct {
		CreateNoWindow uint32 `json:"createNoWindow"`
	}
	return vectors.CreateNoWindow, json.Unmarshal(raw, &vectors)
}

func capturedHelperIsHidden(ctx *host.Context) (host.Outcome, error) {
	flag, err := noWindowFlag(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	command := exec.Command("helper")
	launcher.HideChild(command, false)
	attributes, hidden, flags := launcher.ChildWindowFlags(command)
	windows := runtime.GOOS == "windows"
	if windows && (!attributes || !hidden || flags&flag == 0) {
		return host.Outcome{}, fmt.Errorf("a Windows helper must be hidden with CREATE_NO_WINDOW: %v %v %#x", attributes, hidden, flags)
	}
	if !windows && attributes {
		return host.Outcome{}, fmt.Errorf("a Unix helper must keep its default attributes")
	}
	return host.Outcome{Projection: map[string]any{"windowsHost": windows, "attributes": attributes, "hidden": hidden, "noWindow": flags&flag != 0}}, nil
}

func sharedConsoleIsKept(ctx *host.Context) (host.Outcome, error) {
	flag, err := noWindowFlag(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	command := exec.Command("runtime")
	launcher.HideChild(command, true)
	attributes, hidden, flags := launcher.ChildWindowFlags(command)
	windows := runtime.GOOS == "windows"
	attached := !attributes
	hiddenWithoutConsole := attributes && hidden && flags&flag != 0
	if windows && !attached && !hiddenWithoutConsole {
		return host.Outcome{}, fmt.Errorf("the runtime is neither attached nor hidden: %v %v %#x", attributes, hidden, flags)
	}
	if !windows && !attached {
		return host.Outcome{}, fmt.Errorf("a Unix runtime is never changed")
	}
	return host.Outcome{Projection: map[string]any{"windowsHost": windows, "attachedOrHidden": attached || hiddenWithoutConsole}}, nil
}

// #endregion 🔖️Scenarios

// #region 🔖️Registration

// 🌉️Adapter is the registration entry point the generated host calls.
func Adapter() *host.Adapter {
	return host.NewAdapter("go").
		Subject("captured-helper-is-hidden", capturedHelperIsHidden).
		Subject("shared-console-is-kept", sharedConsoleIsKept)
}

// #endregion 🔖️Registration
