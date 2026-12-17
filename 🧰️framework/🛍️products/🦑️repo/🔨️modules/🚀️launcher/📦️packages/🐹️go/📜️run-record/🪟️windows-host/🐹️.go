//go:build windows

package launcher

import (
	"crypto/rand"
	"encoding/hex"
	"errors"
	"io"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"syscall"
	"unicode/utf16"
	"unsafe"
)

const (
	runReadControl    = 0x20000
	runReadAttributes = 0x80
	runAppendData     = 4
)

type runStorage struct {
	path   string
	sid    string
	held   []syscall.Handle
	closed sync.Once
}

type runACL struct {
	revision, reserved  byte
	size, count, unused uint16
}

type runACE struct {
	kind, flags byte
	size        uint16
	mask, sid   uint32
}

type runACLCalls struct {
	descriptor, security, control, ace *syscall.LazyProc
}

var (
	runSystemDirectory = kernel32.NewProc("GetSystemDirectoryW")
	runLocalFree       = kernel32.NewProc("LocalFree")
	runACLBinding      = sync.OnceValues(loadRunACL)
)

func loadRunACL() (runACLCalls, error) {
	var path [260]uint16
	n, _, err := runSystemDirectory.Call(uintptr(unsafe.Pointer(&path[0])), uintptr(len(path)))
	if n == 0 || n >= uintptr(len(path)) {
		return runACLCalls{}, err
	}
	library := syscall.NewLazyDLL(filepath.Join(syscall.UTF16ToString(path[:n]), "advapi32.dll"))
	calls := runACLCalls{
		descriptor: library.NewProc("ConvertStringSecurityDescriptorToSecurityDescriptorW"),
		security:   library.NewProc("GetSecurityInfo"),
		control:    library.NewProc("GetSecurityDescriptorControl"),
		ace:        library.NewProc("GetAce"),
	}
	for _, call := range []*syscall.LazyProc{calls.descriptor, calls.security, calls.control, calls.ace} {
		if err := call.Find(); err != nil {
			return runACLCalls{}, err
		}
	}
	return calls, nil
}

func runWindowsPath(path string) (*uint16, error) {
	if !filepath.IsAbs(path) || len(utf16.Encode([]rune(path))) > 256 {
		return nil, os.ErrInvalid
	}
	if strings.HasPrefix(path, "\\\\?\\") {
		return syscall.UTF16PtrFromString(path)
	}
	if strings.HasPrefix(path, "\\\\") {
		return syscall.UTF16PtrFromString("\\\\?\\UNC\\" + path[2:])
	}
	return syscall.UTF16PtrFromString("\\\\?\\" + path)
}

func (owned *runStorage) securityAttributes(directory bool) (*syscall.SecurityAttributes, func(), error) {
	calls, err := runACLBinding()
	if err != nil {
		return nil, nil, err
	}
	flags := ""
	if directory {
		flags = "OICI"
	}
	sddl, err := syscall.UTF16PtrFromString("O:" + owned.sid + "D:P(A;" + flags + ";FA;;;" + owned.sid + ")")
	if err != nil {
		return nil, nil, err
	}
	var descriptor uintptr
	success, _, err := calls.descriptor.Call(uintptr(unsafe.Pointer(sddl)), 1, uintptr(unsafe.Pointer(&descriptor)), 0)
	if success == 0 {
		return nil, nil, err
	}
	var attributes syscall.SecurityAttributes
	attributes.Length = uint32(unsafe.Sizeof(attributes))
	attributes.SecurityDescriptor = descriptor
	return &attributes, func() { runLocalFree.Call(descriptor) }, nil
}

func runPhysical(handle syscall.Handle, directory bool) bool {
	var facts syscall.ByHandleFileInformation
	return syscall.GetFileInformationByHandle(handle, &facts) == nil &&
		facts.FileAttributes&syscall.FILE_ATTRIBUTE_REPARSE_POINT == 0 &&
		(facts.FileAttributes&syscall.FILE_ATTRIBUTE_DIRECTORY != 0) == directory
}

func (owned *runStorage) verify(handle syscall.Handle, directory bool) error {
	if !runPhysical(handle, directory) {
		return os.ErrPermission
	}
	calls, err := runACLBinding()
	if err != nil {
		return err
	}
	var owner *syscall.SID
	var acl *runACL
	var descriptor uintptr
	status, _, _ := calls.security.Call(uintptr(handle), 1, 5, uintptr(unsafe.Pointer(&owner)), 0,
		uintptr(unsafe.Pointer(&acl)), 0, uintptr(unsafe.Pointer(&descriptor)))
	if status != 0 {
		return syscall.Errno(status)
	}
	defer runLocalFree.Call(descriptor)
	if owner == nil || acl == nil || acl.count != 1 || descriptor == 0 {
		return os.ErrPermission
	}
	var control uint16
	var revision uint32
	success, _, err := calls.control.Call(descriptor, uintptr(unsafe.Pointer(&control)), uintptr(unsafe.Pointer(&revision)))
	if success == 0 {
		return err
	}
	var ace *runACE
	success, _, err = calls.ace.Call(uintptr(unsafe.Pointer(acl)), 0, uintptr(unsafe.Pointer(&ace)))
	if success == 0 {
		return err
	}
	if ace == nil || uintptr(ace.size) < unsafe.Sizeof(runACE{}) {
		return os.ErrPermission
	}
	ownerSID, err := owner.String()
	if err != nil {
		return err
	}
	trusteeSID, err := (*syscall.SID)(unsafe.Pointer(&ace.sid)).String()
	if err != nil {
		return err
	}
	if !runPrivateACLAdmitted(runWindowsPrivateFacts{
		Directory: directory, Owner: ownerSID == owned.sid, Protected: control&0x1000 != 0,
		Count: int(acl.count), Kind: int(ace.kind), Flags: int(ace.flags), Mask: ace.mask, Size: int(ace.size),
		Trustee: trusteeSID == owned.sid,
	}) {
		return os.ErrPermission
	}
	return nil
}

func openNativeRunDirectory(path string, create bool) (_ *runStorage, err error) {
	if !filepath.IsAbs(path) || filepath.Clean(path) != path {
		return nil, os.ErrInvalid
	}
	sid := currentUser()
	if !strings.HasPrefix(sid, "S-1-") {
		return nil, os.ErrPermission
	}
	owned := &runStorage{path: path, sid: sid}
	defer func() {
		if err != nil {
			owned.close()
		}
	}()
	volume := filepath.VolumeName(path)
	if volume == "" {
		return nil, os.ErrInvalid
	}
	parent := volume + string(os.PathSeparator)
	if len(path) <= len(parent) || !strings.HasPrefix(path, parent) {
		return nil, os.ErrInvalid
	}
	parts := strings.Split(path[len(parent):], string(os.PathSeparator))
	for index, name := range append([]string{""}, parts...) {
		parent = filepath.Join(parent, name)
		native, err := runWindowsPath(parent)
		if err != nil {
			return nil, err
		}
		if create && index == len(parts) {
			attributes, release, err := owned.securityAttributes(true)
			if err != nil {
				return nil, err
			}
			err = syscall.CreateDirectory(native, attributes)
			release()
			if err != nil {
				return nil, err
			}
		}
		handle, err := syscall.CreateFile(native, runReadControl|runReadAttributes,
			syscall.FILE_SHARE_READ|syscall.FILE_SHARE_WRITE, nil, syscall.OPEN_EXISTING,
			syscall.FILE_FLAG_BACKUP_SEMANTICS|syscall.FILE_FLAG_OPEN_REPARSE_POINT, 0)
		if err != nil {
			return nil, err
		}
		owned.held = append(owned.held, handle)
		if !runPhysical(handle, true) {
			return nil, os.ErrPermission
		}
	}
	if err := owned.verify(owned.held[len(owned.held)-1], true); err != nil {
		return nil, err
	}
	return owned, nil
}

func createRunStorage(path string) (*runStorage, error) { return openNativeRunDirectory(path, true) }
func openRunStorage(path string) (*runStorage, error)   { return openNativeRunDirectory(path, false) }

func (owned *runStorage) close() {
	owned.closed.Do(func() {
		for i := len(owned.held) - 1; i >= 0; i-- {
			syscall.CloseHandle(owned.held[i])
		}
	})
}

func (owned *runStorage) file(name string, access, disposition uint32) (*os.File, error) {
	path := filepath.Join(owned.path, name)
	native, err := runWindowsPath(path)
	if err != nil {
		return nil, err
	}
	var attributes *syscall.SecurityAttributes
	if disposition != syscall.OPEN_EXISTING {
		var release func()
		attributes, release, err = owned.securityAttributes(false)
		if err != nil {
			return nil, err
		}
		defer release()
	}
	handle, err := syscall.CreateFile(native, access|runReadControl, 7, attributes, disposition,
		syscall.FILE_FLAG_OPEN_REPARSE_POINT, 0)
	if err != nil {
		return nil, err
	}
	if err := owned.verify(handle, false); err != nil {
		syscall.CloseHandle(handle)
		return nil, err
	}
	return os.NewFile(uintptr(handle), path), nil
}

func (owned *runStorage) readRecord() ([]byte, error) {
	file, err := owned.file(runRecordFile, syscall.GENERIC_READ, syscall.OPEN_EXISTING)
	if err != nil {
		return nil, err
	}
	defer file.Close()
	return io.ReadAll(file)
}

func (owned *runStorage) createOutput() (*os.File, error) {
	return owned.file(runOutputFile, syscall.GENERIC_WRITE, syscall.CREATE_NEW)
}

func (owned *runStorage) openOutput() (*os.File, error) {
	return owned.file(runOutputFile, runAppendData, syscall.OPEN_ALWAYS)
}

func (owned *runStorage) temporary() (*os.File, error) {
	for {
		var nonce [8]byte
		if _, err := rand.Read(nonce[:]); err != nil {
			return nil, err
		}
		file, err := owned.file(".run-"+hex.EncodeToString(nonce[:]), syscall.GENERIC_WRITE, syscall.CREATE_NEW)
		if !errors.Is(err, os.ErrExist) {
			return file, err
		}
	}
}
