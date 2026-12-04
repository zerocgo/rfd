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
		Level:   MessageLevelInfo,
		Buttons: MessageButtonsOk,
	}
}

// Parent returns a pointer to w for assigning to FileDialogOptions.Parent or
// MessageDialogOptions.Parent. It returns nil if w is nil.
func Parent(w ParentWindow) *ParentWindow {
	if w == nil {
		return nil
	}
	return &w
}
