use std::path::{Path, PathBuf};

//todo bad code but it works for now
pub fn unzip_jwpub(input_path: &PathBuf, output_path: &PathBuf) {
    unzip_files_folders(&input_path, &output_path.join("layer1"));
    unzip_files_folders(
        &output_path.join("layer1").join("contents"),
        &output_path.join("layer2"),
    );
    let out = PathBuf::from("./out");
    std::fs::copy(
        output_path.join("layer1").join("manifest.json"),
        &out.join("manifest.json"),
    )
    .unwrap();
    dircpy::copy_dir(output_path.join("layer2"), &out.join("contents")).unwrap();
}

fn unzip_files_folders(file_path: &PathBuf, out_path: &PathBuf) {
    let file_path = Path::new(&file_path);
    let file = std::fs::File::open(file_path).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).unwrap();
        let base_outpath = Path::new(&out_path);
        let outpath = match file.enclosed_name() {
            Some(path) => base_outpath.join(path),
            None => continue,
        };

        if (*file.name()).ends_with('/') {
            println!("File {} extracted to \"{}\"", i, outpath.display());
            std::fs::create_dir_all(&outpath).unwrap();
        } else {
            println!(
                "File {} extracted to \"{}\" ({} bytes)",
                i,
                outpath.display(),
                file.size()
            );
            if let Some(p) = outpath.parent() {
                if !p.exists() {
                    std::fs::create_dir_all(p).unwrap();
                }
            }
            let mut outfile = std::fs::File::create(&outpath).unwrap();
            std::io::copy(&mut file, &mut outfile).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::{PathBuf};
    use temp_dir::TempDir;
    use crate::jwpub_unpack::unzip_jwpub;

    #[test]
    fn jwpub_unpack() {
        let temp_dir = TempDir::new().unwrap();
        let temp_dir_path = PathBuf::from(temp_dir.path());
        let file = PathBuf::from("src/assets/g_E_202311.jwpub");
        unzip_jwpub(&file, &temp_dir_path.join(file.file_name().unwrap()));
        match temp_dir.cleanup() {
            Ok(_) => {}
            Err(e) => {
                eprintln!("{}", e)
            }
        }
    }
}
