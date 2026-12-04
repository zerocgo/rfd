use std::ffi::{c_ulong, c_void};
use std::num::{NonZeroIsize, NonZeroU32};
use std::ptr::NonNull;

use raw_window_handle::{
    AppKitDisplayHandle, AppKitWindowHandle, DisplayHandle, HandleError, HasDisplayHandle,
    HasWindowHandle, RawDisplayHandle, RawWindowHandle, WaylandDisplayHandle, WaylandWindowHandle,
    Win32WindowHandle, WindowHandle, WindowsDisplayHandle, XcbDisplayHandle, XcbWindowHandle,
    XlibDisplayHandle, XlibWindowHandle,
};

struct RawWindow {
    window: RawWindowHandle,
    display: RawDisplayHandle,
}

impl RawWindow {
    fn from_option(parent: Option<rfd::ParentWindow>) -> Result<Option<Self>, rfd::RfdError> {
        let Some(parent) = parent else {
            return Ok(None);
        };
        match parent {
            rfd::ParentWindow::None => Ok(None),
            rfd::ParentWindow::Win32 { hwnd, hinstance } => {
                let Some(hwnd) = NonZeroIsize::new(hwnd as isize) else {
                    return Err(rfd::RfdError::InvalidParentWindow(
                        "Win32 hwnd must not be zero".to_string(),
                    ));
                };
                let mut handle = Win32WindowHandle::new(hwnd);
                handle.hinstance = NonZeroIsize::new(hinstance as isize);
                Ok(Some(Self {
                    window: RawWindowHandle::Win32(handle),
                    display: RawDisplayHandle::Windows(WindowsDisplayHandle::new()),
                }))
            }
            rfd::ParentWindow::AppKit { ns_view } => {
                let Some(ns_view) = NonNull::new(ns_view as *mut c_void) else {
                    return Err(rfd::RfdError::InvalidParentWindow(
                        "AppKit ns_view must not be zero".to_string(),
                    ));
                };
                Ok(Some(Self {
                    window: RawWindowHandle::AppKit(AppKitWindowHandle::new(ns_view)),
                    display: RawDisplayHandle::AppKit(AppKitDisplayHandle::new()),
                }))
            }
            rfd::ParentWindow::Xlib { window } => {
                if window == 0 {
                    return Err(rfd::RfdError::InvalidParentWindow(
                        "Xlib window must not be zero".to_string(),
                    ));
                }
                #[allow(clippy::useless_conversion)]
                let raw_window = c_ulong::try_from(window).map_err(|_| {
                    rfd::RfdError::InvalidParentWindow(format!(
                        "Xlib window ID {window} exceeds platform c_ulong range"
                    ))
                })?;
                Ok(Some(Self {
                    window: RawWindowHandle::Xlib(XlibWindowHandle::new(raw_window)),
                    display: RawDisplayHandle::Xlib(XlibDisplayHandle::new(None, 0)),
                }))
            }
            rfd::ParentWindow::Xcb { window } => {
                let Some(window) = NonZeroU32::new(window) else {
                    return Err(rfd::RfdError::InvalidParentWindow(
                        "Xcb window must not be zero".to_string(),
                    ));
                };
                Ok(Some(Self {
                    window: RawWindowHandle::Xcb(XcbWindowHandle::new(window)),
                    display: RawDisplayHandle::Xcb(XcbDisplayHandle::new(None, 0)),
                }))
            }
            rfd::ParentWindow::Wayland { surface, display } => {
                let Some(surface) = NonNull::new(surface as *mut c_void) else {
                    return Err(rfd::RfdError::InvalidParentWindow(
                        "Wayland surface must not be zero".to_string(),
                    ));
                };
                let Some(display) = NonNull::new(display as *mut c_void) else {
                    return Err(rfd::RfdError::InvalidParentWindow(
                        "Wayland display must not be zero".to_string(),
                    ));
                };
                Ok(Some(Self {
                    window: RawWindowHandle::Wayland(WaylandWindowHandle::new(surface)),
                    display: RawDisplayHandle::Wayland(WaylandDisplayHandle::new(display)),
                }))
            }
        }
    }
}

impl HasWindowHandle for RawWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        // SAFETY: The caller supplies a valid native window handle that
        // outlives the dialog call; `RawWindow` borrows it only while attaching
        // the parent.
        Ok(unsafe { WindowHandle::borrow_raw(self.window) })
    }
}

impl HasDisplayHandle for RawWindow {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        // SAFETY: The caller supplies a valid native display handle (or empty
        // platform display handle) that outlives the dialog call.
        Ok(unsafe { DisplayHandle::borrow_raw(self.display) })
    }
}

#[allow(clippy::needless_pass_by_value)]
#[scarf::bridge]
pub mod rfd {
    use crate::RawWindow;

    #[scarf(export)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum MessageLevel {
        Info,
        Warning,
        Error,
    }

    #[scarf(export)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum MessageButtons {
        Ok,
        OkCancel,
        YesNo,
        YesNoCancel,
    }

    #[scarf(export)]
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum MessageDialogResult {
        Yes,
        No,
        Ok,
        Cancel,
        Custom(String),
    }

    #[scarf(export)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum ParentWindow {
        None,
        Win32 { hwnd: usize, hinstance: usize },
        AppKit { ns_view: usize },
        Xlib { window: u64 },
        Xcb { window: u32 },
        Wayland { surface: usize, display: usize },
    }

    #[scarf(export)]
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum RfdError {
        InvalidFilter(String),
        InvalidParentWindow(String),
    }

    #[scarf(record)]
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct FileFilter {
        pub name: String,
        pub extensions: Vec<String>,
    }

    #[scarf(record)]
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct FileDialogOptions {
        pub title: Option<String>,
        pub directory: Option<String>,
        pub file_name: Option<String>,
        pub filters: Vec<FileFilter>,
        pub can_create_directories: bool,
        pub parent: Option<ParentWindow>,
    }

    #[scarf(record)]
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct MessageDialogOptions {
        pub title: Option<String>,
        pub description: Option<String>,
        pub level: MessageLevel,
        pub buttons: MessageButtons,
        pub parent: Option<ParentWindow>,
    }

    fn normalize_extension(ext: &str) -> Result<&str, RfdError> {
        let trimmed = ext.trim().trim_start_matches('.');
        if trimmed.is_empty() {
            return Err(RfdError::InvalidFilter(
                "filter extension must not be empty".to_string(),
            ));
        }
        if trimmed
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '/' | '\\' | '\0'))
        {
            return Err(RfdError::InvalidFilter(format!(
                "invalid filter extension '{ext}'"
            )));
        }
        Ok(trimmed)
    }

    fn validate_filters(opts: &FileDialogOptions) -> Result<Vec<(&str, Vec<&str>)>, RfdError> {
        let mut normalized = Vec::with_capacity(opts.filters.len());
        for filter in &opts.filters {
            let name = filter.name.trim();
            if name.is_empty() {
                return Err(RfdError::InvalidFilter(
                    "filter name must not be empty".to_string(),
                ));
            }
            if filter.extensions.is_empty() {
                return Err(RfdError::InvalidFilter(format!(
                    "filter '{name}' must specify at least one extension"
                )));
            }
            let mut exts = Vec::with_capacity(filter.extensions.len());
            for ext in &filter.extensions {
                exts.push(normalize_extension(ext)?);
            }
            normalized.push((name, exts));
        }
        Ok(normalized)
    }

    fn map_message_level(level: MessageLevel) -> ::rfd::MessageLevel {
        match level {
            MessageLevel::Info => ::rfd::MessageLevel::Info,
            MessageLevel::Warning => ::rfd::MessageLevel::Warning,
            MessageLevel::Error => ::rfd::MessageLevel::Error,
        }
    }

    fn map_message_buttons(buttons: MessageButtons) -> ::rfd::MessageButtons {
        match buttons {
            MessageButtons::Ok => ::rfd::MessageButtons::Ok,
            MessageButtons::OkCancel => ::rfd::MessageButtons::OkCancel,
            MessageButtons::YesNo => ::rfd::MessageButtons::YesNo,
            MessageButtons::YesNoCancel => ::rfd::MessageButtons::YesNoCancel,
        }
    }

    fn map_message_result(res: ::rfd::MessageDialogResult) -> MessageDialogResult {
        match res {
            ::rfd::MessageDialogResult::Yes => MessageDialogResult::Yes,
            ::rfd::MessageDialogResult::No => MessageDialogResult::No,
            ::rfd::MessageDialogResult::Ok => MessageDialogResult::Ok,
            ::rfd::MessageDialogResult::Cancel => MessageDialogResult::Cancel,
            ::rfd::MessageDialogResult::Custom(label) => MessageDialogResult::Custom(label),
        }
    }

    fn build_file_dialog(opts: &FileDialogOptions) -> Result<::rfd::FileDialog, RfdError> {
        let filters = validate_filters(opts)?;
        let parent = RawWindow::from_option(opts.parent)?;
        let mut dialog =
            ::rfd::FileDialog::new().set_can_create_directories(opts.can_create_directories);
        if let Some(title) = &opts.title {
            dialog = dialog.set_title(title);
        }
        if let Some(directory) = &opts.directory {
            dialog = dialog.set_directory(directory);
        }
        if let Some(file_name) = &opts.file_name {
            dialog = dialog.set_file_name(file_name);
        }
        for (name, exts) in filters {
            dialog = dialog.add_filter(name, &exts);
        }
        if let Some(parent) = parent {
            dialog = dialog.set_parent(&parent);
        }
        Ok(dialog)
    }

    fn build_async_file_dialog(
        opts: &FileDialogOptions,
    ) -> Result<::rfd::AsyncFileDialog, RfdError> {
        let filters = validate_filters(opts)?;
        let parent = RawWindow::from_option(opts.parent)?;
        let mut dialog =
            ::rfd::AsyncFileDialog::new().set_can_create_directories(opts.can_create_directories);
        if let Some(title) = &opts.title {
            dialog = dialog.set_title(title);
        }
        if let Some(directory) = &opts.directory {
            dialog = dialog.set_directory(directory);
        }
        if let Some(file_name) = &opts.file_name {
            dialog = dialog.set_file_name(file_name);
        }
        for (name, exts) in filters {
            dialog = dialog.add_filter(name, &exts);
        }
        if let Some(parent) = parent {
            dialog = dialog.set_parent(&parent);
        }
        Ok(dialog)
    }

    fn build_message_dialog(opts: &MessageDialogOptions) -> Result<::rfd::MessageDialog, RfdError> {
        let parent = RawWindow::from_option(opts.parent)?;
        let mut dialog = ::rfd::MessageDialog::new()
            .set_level(map_message_level(opts.level))
            .set_buttons(map_message_buttons(opts.buttons));
        if let Some(title) = &opts.title {
            dialog = dialog.set_title(title);
        }
        if let Some(description) = &opts.description {
            dialog = dialog.set_description(description);
        }
        if let Some(parent) = parent {
            dialog = dialog.set_parent(&parent);
        }
        Ok(dialog)
    }

    fn build_async_message_dialog(
        opts: &MessageDialogOptions,
    ) -> Result<::rfd::AsyncMessageDialog, RfdError> {
        let parent = RawWindow::from_option(opts.parent)?;
        let mut dialog = ::rfd::AsyncMessageDialog::new()
            .set_level(map_message_level(opts.level))
            .set_buttons(map_message_buttons(opts.buttons));
        if let Some(title) = &opts.title {
            dialog = dialog.set_title(title);
        }
        if let Some(description) = &opts.description {
            dialog = dialog.set_description(description);
        }
        if let Some(parent) = parent {
            dialog = dialog.set_parent(&parent);
        }
        Ok(dialog)
    }

    #[scarf(export)]
    pub fn validate_file_options(opts: FileDialogOptions) -> Result<(), RfdError> {
        validate_filters(&opts)?;
        RawWindow::from_option(opts.parent)?;
        Ok(())
    }

    #[scarf(export)]
    pub fn validate_message_options(opts: MessageDialogOptions) -> Result<(), RfdError> {
        RawWindow::from_option(opts.parent)?;
        Ok(())
    }

    #[scarf(export)]
    pub fn pick_file(opts: FileDialogOptions) -> Result<Option<String>, RfdError> {
        let dialog = build_file_dialog(&opts)?;
        Ok(dialog.pick_file().map(|p| p.to_string_lossy().into_owned()))
    }

    #[scarf(export)]
    pub fn pick_files(opts: FileDialogOptions) -> Result<Vec<String>, RfdError> {
        let dialog = build_file_dialog(&opts)?;
        let paths = dialog
            .pick_files()
            .map(|list| {
                list.into_iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        Ok(paths)
    }

    #[scarf(export)]
    pub fn pick_folder(opts: FileDialogOptions) -> Result<Option<String>, RfdError> {
        let dialog = build_file_dialog(&opts)?;
        Ok(dialog
            .pick_folder()
            .map(|p| p.to_string_lossy().into_owned()))
    }

    #[scarf(export)]
    pub fn pick_folders(opts: FileDialogOptions) -> Result<Vec<String>, RfdError> {
        let dialog = build_file_dialog(&opts)?;
        let paths = dialog
            .pick_folders()
            .map(|list| {
                list.into_iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        Ok(paths)
    }

    #[scarf(export)]
    pub fn save_file(opts: FileDialogOptions) -> Result<Option<String>, RfdError> {
        let dialog = build_file_dialog(&opts)?;
        Ok(dialog.save_file().map(|p| p.to_string_lossy().into_owned()))
    }

    #[scarf(export)]
    pub fn message_dialog(opts: MessageDialogOptions) -> Result<MessageDialogResult, RfdError> {
        let dialog = build_message_dialog(&opts)?;
        Ok(map_message_result(dialog.show()))
    }

    #[scarf(export)]
    pub async fn pick_file_async(opts: FileDialogOptions) -> Result<Option<String>, RfdError> {
        let dialog = build_async_file_dialog(&opts)?;
        Ok(dialog
            .pick_file()
            .await
            .map(|handle| handle.path().to_string_lossy().into_owned()))
    }

    #[scarf(export)]
    pub async fn pick_files_async(opts: FileDialogOptions) -> Result<Vec<String>, RfdError> {
        let dialog = build_async_file_dialog(&opts)?;
        let paths = dialog
            .pick_files()
            .await
            .map(|list| {
                list.into_iter()
                    .map(|handle| handle.path().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        Ok(paths)
    }

    #[scarf(export)]
    pub async fn pick_folder_async(opts: FileDialogOptions) -> Result<Option<String>, RfdError> {
        let dialog = build_async_file_dialog(&opts)?;
        Ok(dialog
            .pick_folder()
            .await
            .map(|handle| handle.path().to_string_lossy().into_owned()))
    }

    #[scarf(export)]
    pub async fn pick_folders_async(opts: FileDialogOptions) -> Result<Vec<String>, RfdError> {
        let dialog = build_async_file_dialog(&opts)?;
        let paths = dialog
            .pick_folders()
            .await
            .map(|list| {
                list.into_iter()
                    .map(|handle| handle.path().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        Ok(paths)
    }

    #[scarf(export)]
    pub async fn save_file_async(opts: FileDialogOptions) -> Result<Option<String>, RfdError> {
        let dialog = build_async_file_dialog(&opts)?;
        Ok(dialog
            .save_file()
            .await
            .map(|handle| handle.path().to_string_lossy().into_owned()))
    }

    #[scarf(export)]
    pub async fn message_dialog_async(
        opts: MessageDialogOptions,
    ) -> Result<MessageDialogResult, RfdError> {
        let dialog = build_async_message_dialog(&opts)?;
        Ok(map_message_result(dialog.show().await))
    }
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use super::rfd::{
        FileDialogOptions, FileFilter, MessageButtons, MessageDialogOptions, MessageLevel,
        ParentWindow, RfdError, message_dialog, message_dialog_async, pick_file, pick_file_async,
        pick_files, pick_files_async, pick_folder, pick_folder_async, pick_folders,
        pick_folders_async, save_file, save_file_async, validate_file_options,
        validate_message_options,
    };

    fn poll_immediate<F: Future>(fut: F) -> F::Output {
        let mut cx = Context::from_waker(Waker::noop());
        let pinned = pin!(fut);
        match pinned.poll(&mut cx) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("expected future to resolve immediately on validation error"),
        }
    }

    fn base_options(filters: Vec<FileFilter>) -> FileDialogOptions {
        FileDialogOptions {
            title: Some("Open File".to_string()),
            directory: Some("/tmp".to_string()),
            file_name: Some("example.txt".to_string()),
            filters,
            can_create_directories: true,
            parent: None,
        }
    }

    fn base_message_options(parent: Option<ParentWindow>) -> MessageDialogOptions {
        MessageDialogOptions {
            title: Some("Notice".to_string()),
            description: Some("Details".to_string()),
            level: MessageLevel::Info,
            buttons: MessageButtons::Ok,
            parent,
        }
    }

    #[test]
    fn accepts_valid_filters() {
        let opts = base_options(vec![
            FileFilter {
                name: "Images".to_string(),
                extensions: vec!["png".to_string(), ".jpg".to_string(), "webp".to_string()],
            },
            FileFilter {
                name: "All Text".to_string(),
                extensions: vec!["txt".to_string()],
            },
        ]);
        assert_eq!(validate_file_options(opts), Ok(()));
    }

    #[test]
    fn accepts_empty_filter_list() {
        assert_eq!(validate_file_options(base_options(Vec::new())), Ok(()));
    }

    #[test]
    fn rejects_empty_filter_name() {
        let opts = base_options(vec![FileFilter {
            name: "   ".to_string(),
            extensions: vec!["png".to_string()],
        }]);
        assert!(matches!(
            validate_file_options(opts),
            Err(RfdError::InvalidFilter(_))
        ));
    }

    #[test]
    fn rejects_empty_extensions_list() {
        let opts = base_options(vec![FileFilter {
            name: "Images".to_string(),
            extensions: Vec::new(),
        }]);
        assert!(matches!(
            validate_file_options(opts),
            Err(RfdError::InvalidFilter(_))
        ));
    }

    #[test]
    fn rejects_empty_or_invalid_extension() {
        for bad in ["", "   ", ".", "..", "png jpg", "a/b", r"a\b"] {
            let opts = base_options(vec![FileFilter {
                name: "Images".to_string(),
                extensions: vec![bad.to_string()],
            }]);
            assert!(
                matches!(validate_file_options(opts), Err(RfdError::InvalidFilter(_))),
                "expected InvalidFilter for extension {bad:?}"
            );
        }
    }

    #[test]
    fn accepts_valid_parent_windows() {
        let valid_parents = [
            None,
            Some(ParentWindow::None),
            Some(ParentWindow::Win32 {
                hwnd: 0x1001,
                hinstance: 0,
            }),
            Some(ParentWindow::Win32 {
                hwnd: 0x1001,
                hinstance: 0x2002,
            }),
            Some(ParentWindow::AppKit { ns_view: 0x3003 }),
            Some(ParentWindow::Xlib { window: 0x4004 }),
            Some(ParentWindow::Xcb { window: 0x5005 }),
            Some(ParentWindow::Wayland {
                surface: 0x6006,
                display: 0x7007,
            }),
        ];

        for parent in valid_parents {
            let mut file_opts = base_options(Vec::new());
            file_opts.parent = parent;
            assert_eq!(validate_file_options(file_opts), Ok(()));
            assert_eq!(
                validate_message_options(base_message_options(parent)),
                Ok(())
            );
        }
    }

    #[test]
    fn rejects_zero_parent_window_handles() {
        let invalid_parents = [
            ParentWindow::Win32 {
                hwnd: 0,
                hinstance: 0,
            },
            ParentWindow::Win32 {
                hwnd: 0,
                hinstance: 0x1234,
            },
            ParentWindow::AppKit { ns_view: 0 },
            ParentWindow::Xlib { window: 0 },
            ParentWindow::Xcb { window: 0 },
            ParentWindow::Wayland {
                surface: 0,
                display: 0x1234,
            },
            ParentWindow::Wayland {
                surface: 0x1234,
                display: 0,
            },
        ];

        for parent in invalid_parents {
            let mut file_opts = base_options(Vec::new());
            file_opts.parent = Some(parent);
            assert!(
                matches!(
                    validate_file_options(file_opts),
                    Err(RfdError::InvalidParentWindow(_))
                ),
                "expected InvalidParentWindow for {parent:?}"
            );
            assert!(
                matches!(
                    validate_message_options(base_message_options(Some(parent))),
                    Err(RfdError::InvalidParentWindow(_))
                ),
                "expected InvalidParentWindow for message dialog {parent:?}"
            );
        }
    }

    #[test]
    fn dialog_entrypoints_validate_before_invoking_os() {
        let invalid_filter = || {
            base_options(vec![FileFilter {
                name: String::new(),
                extensions: vec!["png".to_string()],
            }])
        };
        let invalid_parent = || {
            let mut opts = base_options(Vec::new());
            opts.parent = Some(ParentWindow::Win32 {
                hwnd: 0,
                hinstance: 0,
            });
            opts
        };

        assert!(matches!(
            pick_file(invalid_filter()),
            Err(RfdError::InvalidFilter(_))
        ));
        assert!(matches!(
            pick_files(invalid_filter()),
            Err(RfdError::InvalidFilter(_))
        ));
        assert!(matches!(
            pick_folder(invalid_filter()),
            Err(RfdError::InvalidFilter(_))
        ));
        assert!(matches!(
            pick_folders(invalid_filter()),
            Err(RfdError::InvalidFilter(_))
        ));
        assert!(matches!(
            save_file(invalid_filter()),
            Err(RfdError::InvalidFilter(_))
        ));
        assert!(matches!(
            message_dialog(base_message_options(Some(ParentWindow::AppKit {
                ns_view: 0
            }))),
            Err(RfdError::InvalidParentWindow(_))
        ));

        assert!(matches!(
            poll_immediate(pick_file_async(invalid_filter())),
            Err(RfdError::InvalidFilter(_))
        ));
        assert!(matches!(
            poll_immediate(pick_files_async(invalid_parent())),
            Err(RfdError::InvalidParentWindow(_))
        ));
        assert!(matches!(
            poll_immediate(pick_folder_async(invalid_parent())),
            Err(RfdError::InvalidParentWindow(_))
        ));
        assert!(matches!(
            poll_immediate(pick_folders_async(invalid_parent())),
            Err(RfdError::InvalidParentWindow(_))
        ));
        assert!(matches!(
            poll_immediate(save_file_async(invalid_parent())),
            Err(RfdError::InvalidParentWindow(_))
        ));
        assert!(matches!(
            poll_immediate(message_dialog_async(base_message_options(Some(
                ParentWindow::Xlib { window: 0 }
            )))),
            Err(RfdError::InvalidParentWindow(_))
        ));
    }
}
