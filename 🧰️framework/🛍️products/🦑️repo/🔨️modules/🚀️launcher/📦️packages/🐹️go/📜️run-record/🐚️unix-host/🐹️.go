//go:build !windows

package launcher

import (
	"os"
	"path/filepath"
)

type runStorage struct{ path string }

func createRunStorage(path string) (*runStorage, error) {
	if err := os.Mkdir(path, runPrivateDirectoryMode); err != nil {
		return nil, err
	}
	return &runStorage{path: path}, nil
}

func openRunStorage(path string) (*runStorage, error) { return &runStorage{path: path}, nil }
func (owned *runStorage) close()                      {}

func (owned *runStorage) readRecord() ([]byte, error) {
	return os.ReadFile(filepath.Join(owned.path, runRecordFile))
}

func (owned *runStorage) createOutput() (*os.File, error) {
	return os.OpenFile(filepath.Join(owned.path, runOutputFile), os.O_CREATE|os.O_EXCL|os.O_WRONLY, runPrivateFileMode)
}

func (owned *runStorage) openOutput() (*os.File, error) {
	return os.OpenFile(filepath.Join(owned.path, runOutputFile), os.O_CREATE|os.O_APPEND|os.O_WRONLY, runPrivateFileMode)
}

func (owned *runStorage) temporary() (*os.File, error) {
	return os.CreateTemp(owned.path, ".run-*")
}
