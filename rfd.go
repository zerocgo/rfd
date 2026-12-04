package rfd

// DefaultFileDialogOptions returns sensible defaults for native file and folder
// dialogs.
func DefaultFileDialogOptions() FileDialogOptions {
	return FileDialogOptions{
		CanCreateDirectories: true,
	}
}

// DefaultMessageDialogOptions returns an informational message dialog with a
// single OK button.
func DefaultMessageDialogOptions() MessageDialogOptions {
	return MessageDialogOptions{
		Level:   MessageLevelInfo{},
		Buttons: MessageButtonsOk{},
	}
}
