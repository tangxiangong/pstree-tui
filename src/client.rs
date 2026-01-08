use crate::utils::Storage;
use std::collections::HashMap;
use sysinfo::{ProcessRefreshKind, RefreshKind, System, UpdateKind};

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub name: String,
    pub parent: Option<u32>,
    pub memory: Option<Storage>,
}

#[derive(Debug, Clone, Default)]
pub struct ProcessTreeBuilder {
    memory: bool,
}

impl ProcessTreeBuilder {
    pub fn memory(&mut self) -> &mut Self {
        self.memory = true;
        self
    }

    pub fn build(&self) -> ProcessTree {
        let mut process_refresh_kind = ProcessRefreshKind::nothing()
            .with_user(UpdateKind::Always)
            .with_root(UpdateKind::Always);

        if self.memory {
            process_refresh_kind = process_refresh_kind.with_memory();
        }

        let mut sys =
            System::new_with_specifics(RefreshKind::nothing().with_processes(process_refresh_kind));

        sys.refresh_all();

        let processes = sys
            .processes()
            .iter()
            .map(|(pid, info)| {
                let name = info.name().to_string_lossy().to_string();
                let parent = info.parent().map(|pid| pid.as_u32());
                let memory = if self.memory {
                    Some(Storage::from_bytes(info.memory()))
                } else {
                    None
                };

                (
                    pid.as_u32(),
                    ProcessInfo {
                        name,
                        parent,
                        memory,
                    },
                )
            })
            .collect::<HashMap<_, _>>();

        ProcessTree { processes }
    }
}

#[derive(Debug, Clone)]
pub struct ProcessTree {
    pub processes: HashMap<u32, ProcessInfo>,
}

impl ProcessTree {
    #[inline]
    pub fn get(&self, pid: u32) -> Option<&ProcessInfo> {
        self.processes.get(&pid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get() {
        let builder = ProcessTreeBuilder::default();
        let tree = builder.build();

        assert!(!tree.processes.is_empty());

        #[cfg(target_os = "macos")]
        {
            let launched = tree.get(1).map(|p| p.name.clone());
            assert_eq!(launched, Some("launchd".to_owned()));
        }
    }
}
