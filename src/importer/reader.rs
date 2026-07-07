use std::path::{ Path, PathBuf };

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Entry {
    #[serde(rename = "Team 1")]
    pub team_1: String,
    #[serde(rename = "Team 2")]
    pub team_2: String,
    #[serde(rename = "FT")]
    pub score: String,
}

#[derive(Debug)]
pub struct CsvReader {
    entries: Vec<Entry>,
}

impl CsvReader {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn populate_entries_from_csv(&mut self, csv_path: &Path) {
        let mut rdr = csv::Reader::from_path(csv_path).unwrap();
        for result in rdr.deserialize() {
            let result: Entry = match result {
                Ok(r) => r,
                Err(e) => {
                    panic!("Error in {:?} {:?}", csv_path, Some(e));
                }
            };
            self.entries.push(result);
        }
    }

    pub fn populate_entries_deep(&mut self, csv_path_vec: Vec<PathBuf>) {
        csv_path_vec.iter().for_each(|p| self.populate_entries_from_csv(p));
    }

    pub fn entries(&self) -> &Vec<Entry> {
        &self.entries
    }
}
