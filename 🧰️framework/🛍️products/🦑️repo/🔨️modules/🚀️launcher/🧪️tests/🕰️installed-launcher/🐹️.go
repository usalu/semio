// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 🕰️installed-launcher proves before landing that the launchers already installed on this machine still accept the tree.
// @see ./🐍️.py

// #endregion 🧲️Header

package launcher

import (
	"errors"
	"os/exec"
	"path/filepath"
	"testing"
)

// 🧓️A launcher built before the change still accepts the tree; a machine without an installed launcher or without Python has nothing to ask.
func TestInstalledLaunchersStillAcceptTheTree(t *testing.T) {
	python, err := exec.LookPath("python3")
	if err != nil {
		if python, err = exec.LookPath("python"); err != nil {
			t.Skip("no Python")
		}
	}
	root := testRoot(t)
	script := filepath.Join(root, filepath.FromSlash("🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🧪️tests/🕰️installed-launcher/🐍️.py"))
	output, err := exec.Command(python, "-I", script, root).CombinedOutput()
	var exited *exec.ExitError
	if errors.As(err, &exited) && exited.ExitCode() == 3 {
		t.Skip("no installed launcher")
	}
	t.Log(string(output))
	if err != nil {
		t.Fatal(err)
	}
}
