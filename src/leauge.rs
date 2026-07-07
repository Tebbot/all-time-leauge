use std::collections::HashMap;

use crate::importer::reader::Entry;

#[derive(Debug, Default)]
pub struct Team {
    pub name: String,
    pub played: u32,
    pub won: u32,
    pub drawn: u32,
    pub lost: u32,
    pub gf: u32,
    pub ga: u32,
    pub gd: i32,
    pub points: u32,
}

pub fn format_table(teams: Vec<&Team>) -> String {
    let headers = ["Team", "Won", "Drawn", "Loss", "GF", "GA", "GD", "Points"];

    let rows: Vec<[String; 8]> = teams
        .iter()
        .map(|t| {
            [
                t.name.clone(),
                t.won.to_string(),
                t.drawn.to_string(),
                t.lost.to_string(),
                t.gf.to_string(),
                t.ga.to_string(),
                t.gd.to_string(),
                t.points.to_string(),
            ]
        })
        .collect();

    let mut widths = headers.map(|h| h.len());
    for row in &rows {
        for (i, cell) in row.iter().enumerate() {
            widths[i] = widths[i].max(cell.len());
        }
    }

    let mut out = String::new();

    let mut header_line = format!("{:<width$}", headers[0], width = widths[0]);
    for i in 1..headers.len() {
        header_line.push_str(&format!(" | {:>width$}", headers[i], width = widths[i]));
    }
    out.push_str(&header_line);
    out.push('\n');

    let total_width: usize = widths.iter().sum::<usize>() + (widths.len() - 1) * 3;
    out.push_str(&"-".repeat(total_width));
    out.push('\n');

    for row in &rows {
        let mut line = format!("{:<width$}", row[0], width = widths[0]);
        for i in 1..row.len() {
            line.push_str(&format!(" | {:>width$}", row[i], width = widths[i]));
        }
        out.push_str(&line);
        out.push('\n');
    }

    out
}

#[derive(Debug)]
pub struct LeuageTable {
    teams: HashMap<String, Team>,
}

impl LeuageTable {
    pub fn new() -> Self {
        Self {
            teams: HashMap::new(),
        }
    }

    fn parse_score(score: &str) -> Option<[u8; 2]> {
        let (home, away) = score.split_once('-')?;
        Some([home.trim().parse().ok()?, away.trim().parse().ok()?])
    }

    pub fn populate_teams_from_entry_vec(&mut self, entry_vec: &[Entry]) {
        for Entry { team_1, team_2, score, .. } in entry_vec {
            let Some([home, away]) = Self::parse_score(score) else {
                continue;
            };
            self.update_team(team_1.clone(), [home, away]);
            self.update_team(team_2.clone(), [away, home]);
        }
    }

    pub fn update_team(&mut self, team_name: String, score: [u8; 2]) {
        let team = self.teams.entry(team_name.clone()).or_default();
        if team.name.is_empty() {
            team.name = team_name;
        }

        team.played += 1;
        team.gf += u32::from(score[0]);
        team.ga += u32::from(score[1]);
        team.gd = (team.gf as i32) - (team.ga as i32);

        if score[0] == score[1] {
            team.points += 1;
            team.drawn += 1;
        } else if score[0] > score[1] {
            team.points += 3;
            team.won += 1;
        } else {
            team.lost += 1;
        }
    }

    pub fn sorted_teams(&self) -> Vec<&Team> {
        let mut entries: Vec<&Team> = self.teams.values().collect();
        entries.sort_by(|a, b| b.points.cmp(&a.points));
        entries
    }
}
