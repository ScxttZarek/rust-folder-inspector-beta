use std::{env, fs, io, path::Path, process::ExitCode};

fn inspect(path: &Path) -> io::Result<Vec<(String, u64)>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            files.push((entry.file_name().to_string_lossy().into_owned(), entry.metadata()?.len()));
        }
    }
    files.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() != 1 {
        eprintln!("Uso: folder-inspector <pasta>");
        return ExitCode::from(2);
    }
    match inspect(Path::new(&args[0])) {
        Ok(files) => {
            let total: u128 = files.iter().map(|(_, n)| u128::from(*n)).sum();
            for (name, size) in &files {
                println!("{size:>12} B  {name:?}");
            }
            println!("Arquivos: {} | Total: {} bytes", files.len(), total);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Falha ao inspecionar: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn counts_only_regular_files() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = env::temp_dir().join(format!("folder-inspector-{}-{unique}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("b.txt"), b"abc").unwrap();
        fs::write(dir.join("a.txt"), b"").unwrap();
        fs::create_dir(dir.join("sub")).unwrap();
        fs::write(dir.join("sub/hidden.txt"), b"12345").unwrap();
        let entries = inspect(&dir).unwrap();
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(entries, vec![("a.txt".to_string(), 0), ("b.txt".to_string(), 3)]);
        assert!(inspect(&dir).is_err());
    }
}
