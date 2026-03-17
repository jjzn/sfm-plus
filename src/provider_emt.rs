use std::ops::Deref;
use chrono::{prelude::Local, Duration};
use rocket::{http::Status, serde::Deserialize};
use thiserror::Error;
use ureq::serde_json;

use crate::types::Trip;

const API_TOKEN_URL: &str = "https://www.emtpalma.cat/maas/api/v1/user/create-user-anonimous";

#[derive(Deserialize)]
#[serde(crate = "rocket::serde")]
struct EmtApiToken {
    #[serde(rename = "bearerToken")]
    bearer_token: String
}

impl Deref for EmtApiToken {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.bearer_token
    }
}

#[derive(Deserialize, Debug)]
#[serde(crate = "rocket::serde")]
struct EmtApiItem {
    destination: String,
    seconds: u32,
    arriving: bool,

    #[serde(rename = "atStop")]
    at_stop: bool,

    #[serde(skip)]
    line: String,
}

impl From<EmtApiItem> for Trip {
    fn from(val: EmtApiItem) -> Self {
        // TODO: account for time zones!
        let time = Local::now().time() + Duration::seconds(val.seconds as i64);

        Self {
            headsign: val.destination,
            time: time.into(),
            track: None,
            line: Some(val.line),
        }
    }
}

#[derive(Deserialize, Debug)]
#[serde(crate = "rocket::serde")]
struct EmtApiRoute {
    #[serde(rename = "lineCode")]
    line_code: String,

    head: bool,
    vehicles: Vec<EmtApiItem>
}

impl EmtApiRoute {
    fn to_trips(self) -> Vec<Trip> {
        let line = self.line_code.clone();

        self.vehicles.into_iter().map(|mut item| {
            item.line = line.clone();
            item.into()
        }).collect()
    }
}

#[derive(Error, Debug)]
pub enum EmtError {
    #[error("Network error: {0}")]
    Network(#[from] ureq::Error),

    #[error("IO error: {0}")]
    IO(#[from] std::io::Error),

    #[error("")]
    Parsing(#[from] serde_json::Error)
}

impl From<EmtError> for Status {
    fn from(err: EmtError) -> Self {
        match err {
            EmtError::Network(_) => Status::BadGateway,
            EmtError::IO(_) => Status::InternalServerError,
            EmtError::Parsing(_) => Status::InternalServerError
        }
    }
}

fn fix_json(raw: String) -> String {
    let mut res = String::with_capacity(raw.len());
    let mut in_string = false;

    for ch in raw.chars() {
        match ch {
            '\'' => {
                in_string = !in_string;
                res.push('"');
            },
            '"' if in_string => res.push_str(r#"\""#),
            _ => res.push(ch)
        }
    }

    res.replace("True", "true").replace("False", "false")
}

pub fn retrieve(code: u32) -> Result<Vec<Trip>, EmtError> {
    let token: EmtApiToken = {
        let raw = ureq::post(API_TOKEN_URL)
            .set("Content-Type", "application/json")
            .send_string(r#"{"userTypeId":1,"languageId":1,"deviceTypeId":1,"tokenDevice":""}"#)?
            .into_string()?;

        serde_json::from_str(&fix_json(raw))?
    };

    let api_res: Vec<EmtApiRoute> = {
        let path = format!("https://www.emtpalma.cat/maas/api/v1/agency/stops/{}/timestr", code);
        let bearer = format!("Bearer {}", *token);

        let raw = ureq::get(&path)
            .set("Authorization", &bearer)
            .call()?
            .into_string()?;

        serde_json::from_str(&fix_json(raw))?
    };

    let mut trips: Vec<Trip> = api_res.into_iter().flat_map(EmtApiRoute::to_trips).collect();

    trips.sort_unstable_by_key(|x: &Trip| x.time);
    Ok(trips)
}
