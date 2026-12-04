#[allow(clippy::needless_pass_by_value)]
#[scarf::bridge]
pub mod rfd {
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
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum RfdError {
        InvalidFilter(String),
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
    }

    #[scarf(record)]
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct MessageDialogOptions {
        pub title: Option<String>,
        pub description: Option<String>,
        pub level: MessageLevel,
        pub buttons: MessageButtons,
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

    fn build_file_dialog(opts: &FileDialogOptions) -> Result<::rfd::FileDialog, RfdError> {
        let filters = validate_filters(opts)?;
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
        Ok(dialog)
    }

    fn build_message_dialog(opts: &MessageDialogOptions) -> ::rfd::MessageDialog {
        let level = match opts.level {
            MessageLevel::Info => ::rfd::MessageLevel::Info,
            MessageLevel::Warning => ::rfd::MessageLevel::Warning,
            MessageLevel::Error => ::rfd::MessageLevel::Error,
        };
        let buttons = match opts.buttons {
            MessageButtons::Ok => ::rfd::MessageButtons::Ok,
            MessageButtons::OkCancel => ::rfd::MessageButtons::OkCancel,
            MessageButtons::YesNo => ::rfd::MessageButtons::YesNo,
            MessageButtons::YesNoCancel => ::rfd::MessageButtons::YesNoCancel,
        };
        let mut dialog = ::rfd::MessageDialog::new()
            .set_level(level)
            .set_buttons(buttons);
        if let Some(title) = &opts.title {
            dialog = dialog.set_title(title);
        }
        if let Some(description) = &opts.description {
            dialog = dialog.set_description(description);
        }
        dialog
    }

    #[scarf(export)]
    pub fn validate_file_options(opts: FileDialogOptions) -> Result<(), RfdError> {
        validate_filters(&opts)?;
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
    pub fn message_dialog(opts: MessageDialogOptions) -> MessageDialogResult {
        match build_message_dialog(&opts).show() {
            ::rfd::MessageDialogResult::Yes => MessageDialogResult::Yes,
            ::rfd::MessageDialogResult::No => MessageDialogResult::No,
            ::rfd::MessageDialogResult::Ok => MessageDialogResult::Ok,
            ::rfd::MessageDialogResult::Cancel => MessageDialogResult::Cancel,
            ::rfd::MessageDialogResult::Custom(label) => MessageDialogResult::Custom(label),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::rfd::{
        FileDialogOptions, FileFilter, RfdError, pick_file, pick_files, pick_folder, pick_folders,
        save_file, validate_file_options,
    };

    fn base_options(filters: Vec<FileFilter>) -> FileDialogOptions {
        FileDialogOptions {
            title: Some("Open File".to_string()),
            directory: Some("/tmp".to_string()),
            file_name: Some("example.txt".to_string()),
            filters,
            can_create_directories: true,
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
    fn dialog_entrypoints_validate_before_invoking_os() {
        let invalid = || {
            base_options(vec![FileFilter {
                name: String::new(),
                extensions: vec!["png".to_string()],
            }])
        };
        assert!(matches!(
            pick_file(invalid()),
            Err(RfdError::InvalidFilter(_))
        ));
        assert!(matches!(
            pick_files(invalid()),
            Err(RfdError::InvalidFilter(_))
        ));
        assert!(matches!(
            pick_folder(invalid()),
            Err(RfdError::InvalidFilter(_))
        ));
        assert!(matches!(
            pick_folders(invalid()),
            Err(RfdError::InvalidFilter(_))
        ));
        assert!(matches!(
            save_file(invalid()),
            Err(RfdError::InvalidFilter(_))
        ));
    }
}
