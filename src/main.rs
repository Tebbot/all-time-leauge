use std::{ path::Path, time::{ SystemTime, UNIX_EPOCH } };

use crate::{
    importer::{ files::deep_csv_import, reader::CsvReader },
    leauge::{ LeuageTable, format_table },
};

mod importer;
mod leauge;

fn main() {
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let csvs = deep_csv_import(Path::new("./leauge-collection"));
    let mut reader = CsvReader::new();
    reader.populate_entries_deep(csvs.unwrap());

    let mut leauge = LeuageTable::new();
    leauge.populate_teams_from_entry_vec(reader.entries());
    let sorted = leauge.sorted_teams();

    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let duration = end - start;
    println!("{}", format_table(sorted));
    println!("Finished in {:?}", duration);
}
