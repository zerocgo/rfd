### rfd

[![CI](https://github.com/zerocgo/rfd/actions/workflows/ci.yml/badge.svg)](https://github.com/zerocgo/rfd/actions/workflows/ci.yml)
[![Go Reference](https://pkg.go.dev/badge/github.com/zerocgo/rfd.svg)](https://pkg.go.dev/github.com/zerocgo/rfd)

Zero-`cgo` Go bindings for [`rfd`](https://github.com/PolyMeilex/rfd) powered by [`scarf`](https://github.com/ekesti/scarf).

Opens native file, folder, and message dialogs with `CGO_ENABLED=0` across 64-bit `linux` (pure-Rust D-Bus `xdg-desktop-portal`, no GTK dependency), `darwin` (AppKit), and `windows` (COM / Common Controls v6) on `amd64` and `arm64`.

#### Usage

```sh
go get github.com/zerocgo/rfd
```

##### Synchronous File & Message Dialogs

```go
title := "Open Image"
opts := rfd.DefaultFileDialogOptions()
opts.Title = &title
opts.Filters = []rfd.FileFilter{
	{Name: "Images", Extensions: []string{"png", "jpg", "webp"}},
}

path, err := rfd.PickFile(opts)
if err != nil {
	log.Fatal(err)
}
if path != nil {
	fmt.Println("selected:", *path)
}
```

```go
title := "Confirm"
desc := "Save changes before closing?"
res, err := rfd.MessageDialog(rfd.MessageDialogOptions{
	Title:       &title,
	Description: &desc,
	Level:       rfd.MessageLevelWarning,
	Buttons:     rfd.MessageButtonsYesNoCancel,
})
if err != nil {
	log.Fatal(err)
}
switch res.(type) {
case rfd.MessageDialogResultYes:
	// save and exit
case rfd.MessageDialogResultNo:
	// discard and exit
case rfd.MessageDialogResultCancel:
	// abort
}
```

##### Non-blocking Async Dialogs (`context.Context`)

Use `PickFileAsync`, `PickFilesAsync`, `PickFolderAsync`, `PickFoldersAsync`, `SaveFileAsync`, and `MessageDialogAsync` to open dialogs without pinning the calling Go OS thread and with standard `context.Context` cancellation support:

```go
ctx, cancel := context.WithTimeout(context.Background(), 2*time.Minute)
defer cancel()

opts := rfd.DefaultFileDialogOptions()
path, err := rfd.PickFileAsync(ctx, opts)
if err != nil {
	log.Fatal(err)
}
if path != nil {
	fmt.Println("selected:", *path)
}
```

##### Native Parent Window Handles

Attach dialogs as modal sheets or owned child windows by setting `Parent` on `FileDialogOptions` or `MessageDialogOptions` using `rfd.Parent(...)`:

- Windows: `rfd.ParentWindowWin32{Hwnd: hwnd, Hinstance: hinstance}` (`Hinstance` is optional and may be `0`)
- macOS: `rfd.ParentWindowAppKit{NsView: nsView}`
- Linux (X11): `rfd.ParentWindowXlib{Window: xid}` or `rfd.ParentWindowXcb{Window: xid}`
- Linux (Wayland): `rfd.ParentWindowWayland{Surface: wlSurface, Display: wlDisplay}`

```go
opts := rfd.DefaultFileDialogOptions()
opts.Parent = rfd.Parent(rfd.ParentWindowWin32{Hwnd: hwnd})
path, err := rfd.PickFile(opts)
```

All non-`ParentWindowNone` handles are validated for non-zero pointers/IDs before invoking the OS dialog and return `rfd.RfdErrorInvalidParentWindow` on invalid handles.

##### macOS Main-Thread Requirement

On `darwin` (macOS), AppKit requires modal panels (`NSOpenPanel`, `NSSavePanel`, `NSAlert`) to be presented on the process main thread (OS thread 0). Call `runtime.LockOSThread()` inside `init()` so `main()` stays pinned to the main OS thread:

```go
func init() {
	runtime.LockOSThread()
}
```

If your application already runs a Cocoa event loop (`NSApplication`), pass the host view via `rfd.ParentWindowAppKit{NsView: ...}` and prefer the `*Async` functions so dialogs open as non-blocking AppKit sheets on the main queue.

### License

[MIT](LICENSE). Made by [Ray](https://github.com/so1ve) & [Ekesti Labs](https://github.com/ekesti) with ♥️
