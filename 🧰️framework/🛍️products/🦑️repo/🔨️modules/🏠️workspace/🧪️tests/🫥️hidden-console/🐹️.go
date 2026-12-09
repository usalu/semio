// 🫥️ Go side of the hidden console case: the subject half builds a registered tool command and reads back its process attributes.
package adapter

import (
	"reflect"
	"runtime"

	workspace "github.com/usalu/semio/repo/workspace"
	host "semio.tech/repo/test"
)

// region 🔖️Scenarios

const createNoWindow = 0x08000000

func toolCommandIsHidden(ctx *host.Context) (host.Outcome, error) {
	command := workspace.ToolCommand("git", "--version")
	projection := map[string]any{"platform": "unix", "hidden": false, "noWindow": false, "attributesUntouched": command.SysProcAttr == nil}
	if runtime.GOOS == "windows" {
		attributes := reflect.ValueOf(command.SysProcAttr)
		projection["platform"] = "windows"
		projection["attributesUntouched"] = attributes.IsNil()
		if !attributes.IsNil() {
			projection["hidden"] = attributes.Elem().FieldByName("HideWindow").Bool()
			projection["noWindow"] = attributes.Elem().FieldByName("CreationFlags").Uint()&createNoWindow != 0
		}
	}
	return host.Outcome{Projection: projection}, nil
}

// endregion 🔖️Scenarios

// region 🔖️Registration

// 🌉️Adapter is the registration entry point the generated host calls.
func Adapter() *host.Adapter {
	return host.NewAdapter("go").
		Subject("tool-command-is-hidden", toolCommandIsHidden)
}

// endregion 🔖️Registration
