use std::{ error::Error, fs, path::{ Path, PathBuf } };

pub fn deep_csv_import(path: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut imported_csv: Vec<PathBuf> = Vec::new();

    if path.is_dir() {
        for entry in fs::read_dir(path).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_dir() {
                let mut recursive = deep_csv_import(&path).unwrap();
                imported_csv.append(&mut recursive);
            } else {
                imported_csv.push(path);
            }
        }
    }
    Ok(imported_csv)
}
