package rfd

import (
	"errors"
	"os"
	"path/filepath"
	"testing"

	scarf "github.com/ekesti/scarf/runtime"
)

func testLibPath(t testing.TB) string {
	t.Helper()
	if p := os.Getenv("SCARF_TEST_LIB"); p != "" {
		return p
	}
	return filepath.Join("target", "release", scarf.PlatformLibFilename(DefaultLibName))
}

func initDefaultForTest(t testing.TB) {
	t.Helper()
	SetDefaultOptions(scarf.WithPath(testLibPath(t)))
	if err := Init(); err != nil {
		t.Fatalf("Init: %v", err)
	}
}

func TestDefaults(t *testing.T) {
	fileOpts := DefaultFileDialogOptions()
	if !fileOpts.CanCreateDirectories {
		t.Fatalf("DefaultFileDialogOptions().CanCreateDirectories = false, want true")
	}
	if fileOpts.Title != nil || fileOpts.Directory != nil || fileOpts.FileName != nil || len(fileOpts.Filters) != 0 {
		t.Fatalf("DefaultFileDialogOptions() = %+v, want empty optional fields", fileOpts)
	}

	msgOpts := DefaultMessageDialogOptions()
	if _, ok := msgOpts.Level.(MessageLevelInfo); !ok {
		t.Fatalf("DefaultMessageDialogOptions().Level = %T, want MessageLevelInfo", msgOpts.Level)
	}
	if _, ok := msgOpts.Buttons.(MessageButtonsOk); !ok {
		t.Fatalf("DefaultMessageDialogOptions().Buttons = %T, want MessageButtonsOk", msgOpts.Buttons)
	}
}

func TestValidateFileOptions(t *testing.T) {
	initDefaultForTest(t)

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

func TestDialogFunctionsRejectInvalidFiltersBeforeOSCall(t *testing.T) {
	initDefaultForTest(t)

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
}
