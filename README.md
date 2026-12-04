### rfd

[![CI](https://github.com/zerocgo/rfd/actions/workflows/ci.yml/badge.svg)](https://github.com/zerocgo/rfd/actions/workflows/ci.yml)
[![Go Reference](https://pkg.go.dev/badge/github.com/zerocgo/rfd.svg)](https://pkg.go.dev/github.com/zerocgo/rfd)

Zero-`cgo` Go bindings for [`rfd`](https://github.com/PolyMeilex/rfd) powered by [`scarf`](https://github.com/ekesti/scarf).

Opens native file, folder, and message dialogs with `CGO_ENABLED=0` across 64-bit `linux` (pure-Rust D-Bus `xdg-desktop-portal`, no GTK dependency), `darwin` (AppKit), and `windows` (COM / Common Controls v6) on `amd64` and `arm64`.

#### Usage

```sh
go get github.com/zerocgo/rfd
```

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
res := rfd.MessageDialog(rfd.MessageDialogOptions{
	Title:       &title,
	Description: &desc,
	Level:       rfd.MessageLevelWarning{},
	Buttons:     rfd.MessageButtonsYesNoCancel{},
})
switch res.(type) {
case rfd.MessageDialogResultYes:
	// save and exit
case rfd.MessageDialogResultNo:
	// discard and exit
case rfd.MessageDialogResultCancel:
	// abort
}
```

### License

[MIT](LICENSE). Made by [Ray](https://github.com/so1ve) & [Ekesti Labs](https://github.com/ekesti) with ♥️
