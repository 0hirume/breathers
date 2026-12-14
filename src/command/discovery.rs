use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use ignore::{IncrementalIgnore, WalkBuilder};

use crate::{configuration, error::Failure, languages::Language};

use super::{arguments::Arguments, settings::Settings};

struct Discovery<'arguments> {
    arguments: &'arguments Arguments,
    files: BTreeMap<PathBuf, Arc<Settings>>,
    directories: BTreeSet<PathBuf>,
    settings: BTreeMap<PathBuf, Arc<Settings>>,
}

impl Discovery<'_> {
    fn collect(
        &mut self,
        path: &Path,
        directory: bool,
        ignores: &mut IncrementalIgnore,
    ) -> Result<(), Failure> {
        if directory
            && path.file_name().is_some_and(|name| {
                matches!(
                    name.to_str(),
                    Some(".git" | "target" | ".venv" | "node_modules")
                )
            })
        {
            return Ok(());
        }

        let relative = path
            .strip_prefix(ignores.root())
            .map_err(|error| Failure::from(error.to_string()))?;

        let (matched, error) = ignores.matched_with_errors(relative, directory);

        if let Some(error) = error {
            return Err(Failure::from(error.to_string()).context(&path.display().to_string()));
        }

        if matched.is_ignore() {
            return Ok(());
        }

        let settings = self.settings(if directory {
            path
        } else {
            path.parent().ok_or("Source file has no parent directory")?
        })?;

        if directory {
            if settings.selection.excluded(path, true)
                || !self.directories.insert(path.to_path_buf())
            {
                return Ok(());
            }

            for entry in fs::read_dir(path)
                .map_err(|error| Failure::from(error).context(&path.display().to_string()))?
            {
                let entry = entry
                    .map_err(|error| Failure::from(error).context(&path.display().to_string()))?;

                let kind = entry.file_type().map_err(|error| {
                    Failure::from(error).context(&entry.path().display().to_string())
                })?;

                if kind.is_symlink() {
                    continue;
                }

                let path = entry.path();

                if (kind.is_dir() && !settings.selection.excluded(&path, true))
                    || (kind.is_file() && Language::infer(&path).is_some())
                {
                    self.collect(&path, kind.is_dir(), ignores)?;
                }
            }
        } else if settings.selection.includes(path) {
            self.files.insert(path.to_path_buf(), settings);
        }

        Ok(())
    }

    fn settings(&mut self, directory: &Path) -> Result<Arc<Settings>, Failure> {
        if let Some(settings) = self.settings.get(directory) {
            return Ok(Arc::clone(settings));
        }

        let settings = match directory.parent() {
            Some(parent)
                if self.arguments.config.is_some()
                    || matches!(
                        directory.join(configuration::FILENAME).try_exists(),
                        Ok(false)
                    ) =>
            {
                self.settings(parent)?
            }

            _ => Arc::new(Settings::load(self.arguments, directory)?),
        };

        self.settings
            .insert(directory.to_path_buf(), Arc::clone(&settings));

        Ok(settings)
    }
}

pub(super) fn collect(arguments: &Arguments) -> Result<BTreeMap<PathBuf, Arc<Settings>>, Failure> {
    let mut discovery = Discovery {
        arguments,
        files: BTreeMap::new(),
        directories: BTreeSet::new(),
        settings: BTreeMap::new(),
    };

    for path in &arguments.paths {
        let canonical = fs::canonicalize(path)
            .map_err(|error| Failure::from(error).context(&path.display().to_string()))?;

        let metadata = fs::metadata(&canonical)
            .map_err(|error| Failure::from(error).context(&canonical.display().to_string()))?;

        let directory = metadata.is_dir();

        discovery.settings(if directory {
            canonical.as_path()
        } else {
            canonical
                .parent()
                .ok_or("Source file has no parent directory")?
        })?;

        if !directory && !metadata.is_file() {
            return Err(format!("{}: expected a file or directory", canonical.display()).into());
        }

        let root = if directory {
            canonical.parent().unwrap_or(&canonical)
        } else {
            &canonical
        };

        let mut ignores = WalkBuilder::new(root)
            .hidden(false)
            .ignore(false)
            .git_global(false)
            .git_exclude(false)
            .require_git(false)
            .build_matchers()
            .pop()
            .ok_or("Missing Git ignore matcher")?;

        discovery.collect(&canonical, directory, &mut ignores)?;
    }

    Ok(discovery.files)
}
