use std::path::Path;

use anyhow::{Result, bail};
use rusqlite::{Connection, OptionalExtension, params};

use super::parse::ParsedCourse;

pub fn open_song_db(game_dir: &Path) -> Result<Connection> {
    let path = game_dir.join("LR2files").join("Database").join("song.db");
    if !path.exists() {
        bail!("song.db not found at {}", path.display());
    }
    Ok(Connection::open(path)?)
}

pub fn ensure_course_tables(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS expert(
            id INTEGER primary key,
            title TEXT,
            line INTEGER,
            hash TEXT,
            ir INTEGER
        );
        CREATE TABLE IF NOT EXISTS nonstop(
            id INTEGER primary key,
            title TEXT,
            line INTEGER,
            hash TEXT,
            ir INTEGER
        );
        CREATE TABLE IF NOT EXISTS grade(
            id INTEGER primary key,
            title TEXT,
            line INTEGER,
            hash TEXT,
            ir INTEGER
        );
        "#,
    )?;
    Ok(())
}

pub fn table_for_type(course_type: i32) -> Option<&'static str> {
    match course_type {
        0 => Some("expert"),
        1 => Some("nonstop"),
        2 => Some("grade"),
        _ => None,
    }
}

pub fn insert_course_if_absent(
    conn: &Connection,
    table: &str,
    course: &ParsedCourse,
) -> Result<bool> {
    let exists: Option<i32> = conn
        .query_row(
            &format!("SELECT 1 FROM {table} WHERE hash = ?1 LIMIT 1"),
            params![course.hash],
            |row| row.get(0),
        )
        .optional()?;

    if exists.is_some() {
        return Ok(false);
    }

    conn.execute(
        &format!("INSERT INTO {table} (title, line, hash, ir) VALUES (?1, ?2, ?3, 0)"),
        params![course.title, course.line, course.hash],
    )?;
    Ok(true)
}
