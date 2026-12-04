package rfd

import (
	"context"
	"errors"
	"os"
	"testing"

	scarf "github.com/ekesti/scarf/runtime"
)

func initTestLib(t testing.TB) {
	t.Helper()
	if p := os.Getenv("SCARF_TEST_LIB"); p != "" {
		SetDefaultOptions(scarf.WithPath(p))
		if err := Init(); err != nil {
			t.Fatalf("Init(%q): %v", p, err)
		}
		return
	}
	if err := Init(); err != nil {
		if os.Getenv("SCARF_REQUIRE_EMBEDDED") != "" {
			t.Fatalf("Init() with embedded library failed: %v", err)
		}
		t.Skipf("skipping FFI test (set SCARF_TEST_LIB or build with embedded library): %v", err)
	}
}

func TestDefaults(t *testing.T) {
	fileOpts := DefaultFileDialogOptions()
	if !fileOpts.CanCreateDirectories {
		t.Fatalf("DefaultFileDialogOptions().CanCreateDirectories = false, want true")
	}
	if fileOpts.Title != nil || fileOpts.Directory != nil || fileOpts.FileName != nil || len(fileOpts.Filters) != 0 || fileOpts.Parent != nil {
		t.Fatalf("DefaultFileDialogOptions() = %+v, want empty optional fields", fileOpts)
	}

	msgOpts := DefaultMessageDialogOptions()
	if msgOpts.Level != MessageLevelInfo {
		t.Fatalf("DefaultMessageDialogOptions().Level = %v, want MessageLevelInfo", msgOpts.Level)
	}
	if msgOpts.Buttons != MessageButtonsOk {
		t.Fatalf("DefaultMessageDialogOptions().Buttons = %v, want MessageButtonsOk", msgOpts.Buttons)
	}
	if msgOpts.Parent != nil {
		t.Fatalf("DefaultMessageDialogOptions().Parent = %v, want nil", msgOpts.Parent)
	}

	if got := Parent(nil); got != nil {
		t.Fatalf("Parent(nil) = %v, want nil", got)
	}
	if got := Parent(ParentWindowWin32{Hwnd: 0x1234}); got == nil {
		t.Fatalf("Parent(Win32) = nil, want non-nil")
	}
}

func TestValidateFileOptions(t *testing.T) {
	initTestLib(t)

	title := "Select image"
	dir := "/tmp"
	fileName := "photo.png"

	valid := FileDialogOptions{
		Title:     &title,
		Directory: &dir,
		FileName:  &fileName,
		Filters: []FileFilter{
			{Name: "Images", Extensions: []string{"png", ".jpg", "webp"}},
			{Name: "SVG", Extensions: []string{"svg"}},
		},
		CanCreateDirectories: true,
	}
	if err := ValidateFileOptions(valid); err != nil {
		t.Fatalf("ValidateFileOptions(valid) = %v, want nil", err)
	}

	if err := ValidateFileOptions(DefaultFileDialogOptions()); err != nil {
		t.Fatalf("ValidateFileOptions(default) = %v, want nil", err)
	}

	validParents := []struct {
		name   string
		parent *ParentWindow
	}{
		{name: "nil", parent: nil},
		{name: "none", parent: Parent(ParentWindowNone{})},
		{name: "win32_hwnd_only", parent: Parent(ParentWindowWin32{Hwnd: 0x1001})},
		{name: "win32_with_hinstance", parent: Parent(ParentWindowWin32{Hwnd: 0x1001, Hinstance: 0x2002})},
		{name: "appkit", parent: Parent(ParentWindowAppKit{NsView: 0x3003})},
		{name: "xlib", parent: Parent(ParentWindowXlib{Window: 0x4004})},
		{name: "xcb", parent: Parent(ParentWindowXcb{Window: 0x5005})},
		{name: "wayland", parent: Parent(ParentWindowWayland{Surface: 0x6006, Display: 0x7007})},
	}

	for _, tc := range validParents {
		t.Run("valid_parent/"+tc.name, func(t *testing.T) {
			opts := DefaultFileDialogOptions()
			opts.Parent = tc.parent
			if err := ValidateFileOptions(opts); err != nil {
				t.Fatalf("ValidateFileOptions(%s) = %v, want nil", tc.name, err)
			}

			msgOpts := DefaultMessageDialogOptions()
			msgOpts.Parent = tc.parent
			if err := ValidateMessageOptions(msgOpts); err != nil {
				t.Fatalf("ValidateMessageOptions(%s) = %v, want nil", tc.name, err)
			}
		})
	}

	invalidCases := []struct {
		name    string
		filters []FileFilter
	}{
		{
			name:    "empty filter name",
			filters: []FileFilter{{Name: "", Extensions: []string{"png"}}},
		},
		{
			name:    "whitespace filter name",
			filters: []FileFilter{{Name: "   ", Extensions: []string{"png"}}},
		},
		{
			name:    "empty extensions slice",
			filters: []FileFilter{{Name: "Images", Extensions: nil}},
		},
		{
			name:    "empty extension string",
			filters: []FileFilter{{Name: "Images", Extensions: []string{"png", ""}}},
		},
		{
			name:    "dot-only extension",
			filters: []FileFilter{{Name: "Images", Extensions: []string{"."}}},
		},
		{
			name:    "extension with path separator",
			filters: []FileFilter{{Name: "Images", Extensions: []string{"foo/bar"}}},
		},
	}

	for _, tc := range invalidCases {
		t.Run(tc.name, func(t *testing.T) {
			err := ValidateFileOptions(FileDialogOptions{Filters: tc.filters})
			var filterErr RfdErrorInvalidFilter
			if !errors.As(err, &filterErr) {
				t.Fatalf("expected RfdErrorInvalidFilter, got %T (%v)", err, err)
			}
			if filterErr.Value == "" {
				t.Fatalf("expected non-empty error message")
			}
		})
	}
}

func TestInvalidParentWindow(t *testing.T) {
	initTestLib(t)

	invalidParents := []struct {
		name   string
		parent ParentWindow
	}{
		{name: "win32_zero_hwnd", parent: ParentWindowWin32{Hwnd: 0, Hinstance: 0}},
		{name: "win32_zero_hwnd_nonzero_hinstance", parent: ParentWindowWin32{Hwnd: 0, Hinstance: 0x1234}},
		{name: "appkit_zero_ns_view", parent: ParentWindowAppKit{NsView: 0}},
		{name: "xlib_zero_window", parent: ParentWindowXlib{Window: 0}},
		{name: "xcb_zero_window", parent: ParentWindowXcb{Window: 0}},
		{name: "wayland_zero_surface", parent: ParentWindowWayland{Surface: 0, Display: 0x1234}},
		{name: "wayland_zero_display", parent: ParentWindowWayland{Surface: 0x1234, Display: 0}},
	}

	assertParentErr := func(t *testing.T, op string, err error) {
		t.Helper()
		var parentErr RfdErrorInvalidParentWindow
		if !errors.As(err, &parentErr) {
			t.Fatalf("%s: expected RfdErrorInvalidParentWindow, got %T (%v)", op, err, err)
		}
		if parentErr.Value == "" {
			t.Fatalf("%s: expected non-empty error message", op)
		}
	}

	ctx := context.Background()

	for _, tc := range invalidParents {
		t.Run(tc.name, func(t *testing.T) {
			fileOpts := DefaultFileDialogOptions()
			fileOpts.Parent = Parent(tc.parent)

			assertParentErr(t, "ValidateFileOptions", ValidateFileOptions(fileOpts))
			_, err := PickFile(fileOpts)
			assertParentErr(t, "PickFile", err)
			_, err = PickFileAsync(ctx, fileOpts)
			assertParentErr(t, "PickFileAsync", err)

			msgOpts := DefaultMessageDialogOptions()
			msgOpts.Parent = Parent(tc.parent)

			assertParentErr(t, "ValidateMessageOptions", ValidateMessageOptions(msgOpts))
			_, err = MessageDialog(msgOpts)
			assertParentErr(t, "MessageDialog", err)
			_, err = MessageDialogAsync(ctx, msgOpts)
			assertParentErr(t, "MessageDialogAsync", err)
		})
	}
}

func TestDialogFunctionsRejectInvalidFiltersBeforeOSCall(t *testing.T) {
	initTestLib(t)

	invalid := FileDialogOptions{
		Filters: []FileFilter{{Name: "", Extensions: []string{"txt"}}},
	}

	checkErr := func(name string, err error) {
		t.Helper()
		var filterErr RfdErrorInvalidFilter
		if !errors.As(err, &filterErr) {
			t.Fatalf("%s: expected RfdErrorInvalidFilter, got %T (%v)", name, err, err)
		}
	}

	_, err := PickFile(invalid)
	checkErr("PickFile", err)

	_, err = PickFiles(invalid)
	checkErr("PickFiles", err)

	_, err = PickFolder(invalid)
	checkErr("PickFolder", err)

	_, err = PickFolders(invalid)
	checkErr("PickFolders", err)

	_, err = SaveFile(invalid)
	checkErr("SaveFile", err)

	ctx := context.Background()

	_, err = PickFileAsync(ctx, invalid)
	checkErr("PickFileAsync", err)

	_, err = PickFilesAsync(ctx, invalid)
	checkErr("PickFilesAsync", err)

	_, err = PickFolderAsync(ctx, invalid)
	checkErr("PickFolderAsync", err)

	_, err = PickFoldersAsync(ctx, invalid)
	checkErr("PickFoldersAsync", err)

	_, err = SaveFileAsync(ctx, invalid)
	checkErr("SaveFileAsync", err)
}

func TestAsyncDialogsRespectCanceledContext(t *testing.T) {
	initTestLib(t)

	ctx, cancel := context.WithCancel(context.Background())
	cancel()

	fileOpts := DefaultFileDialogOptions()
	msgOpts := DefaultMessageDialogOptions()

	checkCanceled := func(name string, err error) {
		t.Helper()
		if !errors.Is(err, context.Canceled) {
			t.Fatalf("%s: expected context.Canceled, got %v", name, err)
		}
	}

	_, err := PickFileAsync(ctx, fileOpts)
	checkCanceled("PickFileAsync", err)

	_, err = PickFilesAsync(ctx, fileOpts)
	checkCanceled("PickFilesAsync", err)

	_, err = PickFolderAsync(ctx, fileOpts)
	checkCanceled("PickFolderAsync", err)

	_, err = PickFoldersAsync(ctx, fileOpts)
	checkCanceled("PickFoldersAsync", err)

	_, err = SaveFileAsync(ctx, fileOpts)
	checkCanceled("SaveFileAsync", err)

	_, err = MessageDialogAsync(ctx, msgOpts)
	checkCanceled("MessageDialogAsync", err)
}
