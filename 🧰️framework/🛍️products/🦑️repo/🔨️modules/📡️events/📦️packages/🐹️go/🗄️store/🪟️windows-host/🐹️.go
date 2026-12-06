//go:build windows

package events

import (
	"fmt"
	"math"
	"os"
	"syscall"
	"unsafe"
)

var lockEventFile = syscall.NewLazyDLL("kernel32.dll").NewProc("LockFileEx")

func openEventFile(path string, access, action uint32) (syscall.Handle, error) {
	name, err := syscall.UTF16PtrFromString(path)
	if err != nil {
		return syscall.InvalidHandle, err
	}
	handle, err := syscall.CreateFile(name, access, syscall.FILE_SHARE_READ|syscall.FILE_SHARE_WRITE|syscall.FILE_SHARE_DELETE,
		nil, action, syscall.FILE_FLAG_OPEN_REPARSE_POINT, 0)
	if err != nil {
		return syscall.InvalidHandle, &os.PathError{Op: "open", Path: path, Err: err}
	}
	return handle, nil
}

func openEventLock(path string) (*os.File, error) {
	handle, err := openEventFile(path, syscall.GENERIC_READ|syscall.GENERIC_WRITE, syscall.OPEN_ALWAYS)
	if err != nil {
		return nil, err
	}
	file := os.NewFile(uintptr(handle), path)
	if err := verifyEventHandle(path, handle); err != nil {
		file.Close()
		return nil, err
	}
	return file, nil
}

func tryEventLock(file *os.File) (bool, error) {
	overlap := syscall.Overlapped{}
	const exclusiveImmediate = 3
	const lockViolation = syscall.Errno(33)
	result, _, err := lockEventFile.Call(file.Fd(), exclusiveImmediate, 0, math.MaxUint32, math.MaxUint32, uintptr(unsafe.Pointer(&overlap)))
	if result != 0 {
		return true, nil
	}
	if err == lockViolation {
		return false, nil
	}
	return false, err
}

func verifyEventLinks(path string, info os.FileInfo) error {
	const readAttributes = 0x80
	handle, err := openEventFile(path, readAttributes, syscall.OPEN_EXISTING)
	if err != nil {
		return err
	}
	file := os.NewFile(uintptr(handle), path)
	defer file.Close()
	if err := verifyEventHandle(path, handle); err != nil {
		return err
	}
	opened, err := file.Stat()
	if err != nil {
		return err
	}
	if !os.SameFile(opened, info) {
		return fmt.Errorf("original physical event log file required: %s", path)
	}
	return nil
}

func verifyEventHandle(path string, handle syscall.Handle) error {
	var info syscall.ByHandleFileInformation
	if err := syscall.GetFileInformationByHandle(handle, &info); err != nil {
		return err
	}
	if info.FileAttributes&(syscall.FILE_ATTRIBUTE_DIRECTORY|syscall.FILE_ATTRIBUTE_REPARSE_POINT) != 0 || info.NumberOfLinks != 1 {
		return fmt.Errorf("original physical event log file required: %s", path)
	}
	return nil
}
