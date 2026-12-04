use std::{fs, path::Path};

use anyhow::{Context, Result, bail};
use encoding_rs::SHIFT_JIS;
use serde::Deserialize;

pub struct ParsedCourse {
    pub title: String,
    pub line: i32,
    pub hash: String,
    pub course_type: i32,
}

#[derive(Deserialize)]
struct CourseListXml {
    #[serde(rename = "course", default)]
    courses: Vec<CourseXml>,
}

#[derive(Deserialize)]
struct CourseXml {
    title: String,
    line: String,
    hash: String,
    #[serde(rename = "type")]
    course_type: String,
}

pub fn parse_lr2crs_file(path: &Path) -> Result<Vec<ParsedCourse>> {
    let bytes = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let (cow, _, _) = SHIFT_JIS.decode(&bytes);
    parse_lr2crs_xml(&cow)
}

pub fn parse_lr2crs_xml(xml: &str) -> Result<Vec<ParsedCourse>> {
    let list: CourseListXml = quick_xml::de::from_str(xml).context("parse .lr2crs XML")?;
    if list.courses.is_empty() {
        bail!("no <course> entries found");
    }

    let mut out = Vec::with_capacity(list.courses.len());
    for (i, c) in list.courses.into_iter().enumerate() {
        let title = c.title.trim().to_string();
        let hash = c.hash.trim().to_string();
        if title.is_empty() {
            bail!("course #{}: empty title", i + 1);
        }
        if hash.is_empty() {
            bail!("course #{}: empty hash", i + 1);
        }
        let line: i32 = c
            .line
            .trim()
            .parse()
            .with_context(|| format!("course #{}: invalid line '{}'", i + 1, c.line))?;
        let course_type: i32 = c
            .course_type
            .trim()
            .parse()
            .with_context(|| format!("course #{}: invalid type '{}'", i + 1, c.course_type))?;
        out.push(ParsedCourse {
            title,
            line,
            hash,
            course_type,
        });
    }
    Ok(out)
}
