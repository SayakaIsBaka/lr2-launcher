pub mod db;
pub mod parse;

use std::path::Path;

use anyhow::Result;

#[derive(Default)]
pub struct ImportSummary {
    pub added: usize,
    pub skipped: usize,
    pub unknown_type: usize,
    pub errors: Vec<String>,
}

pub fn import_lr2crs_files(game_dir: &Path, paths: &[impl AsRef<Path>]) -> Result<ImportSummary> {
    let conn = db::open_song_db(game_dir)?;
    db::ensure_course_tables(&conn)?;

    let mut summary = ImportSummary::default();
    let tx = conn.unchecked_transaction()?;

    for path in paths {
        let path = path.as_ref();
        let file_name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("<unknown>");

        let courses = match parse::parse_lr2crs_file(path) {
            Ok(c) => c,
            Err(e) => {
                summary
                    .errors
                    .push(format!("{file_name}: {e:#}"));
                continue;
            }
        };

        for course in courses {
            let Some(table) = db::table_for_type(course.course_type) else {
                summary.unknown_type += 1;
                continue;
            };

            match db::insert_course_if_absent(&tx, table, &course) {
                Ok(true) => summary.added += 1,
                Ok(false) => summary.skipped += 1,
                Err(e) => summary
                    .errors
                    .push(format!("{file_name} ({}): {e:#}", course.title)),
            }
        }
    }

    tx.commit()?;
    Ok(summary)
}
