use std::ops::Deref;

use chrono::{prelude::Local, Duration};
use rocket::serde::{Deserialize, Serialize};

use crate::types::*;

const API_TOKEN_URL: &str = "https://www.emtpalma.cat/maas/api/v1/user/create-user-anonimous";

#[derive(Deserialize)]
#[serde(crate = "rocket::serde")]
struct EmtApiToken {
    bearer_token: String
}

impl Deref for EmtApiToken {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.bearer_token
    }
}

#[derive(Deserialize)]
#[serde(crate = "rocket::serde")]
struct EmtApiItem {
    code: String,
    destination: String,
    seconds: u32,
    at_stop: bool,
    arriving: bool,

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

#[derive(Deserialize)]
#[serde(crate = "rocket::serde")]
struct EmtApiRoute {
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

#[derive(Debug, Serialize)]
#[serde(crate = "rocket::serde")]
pub enum Error {
    RemoteError(u16),
    NetworkError,
    MissingToken,
    IOError,
}

impl std::error::Error for Error {}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::RemoteError(code) => write!(f, "Remote server error, status code {}", code),
            Self::NetworkError => write!(f, "Network error"),
            Self::MissingToken => write!(f, "No API token could be found"),
            Self::IOError => write!(f, "Generic I/O error"),
        }
    }
}

impl From<ureq::Error> for Error {
    fn from(err: ureq::Error) -> Self {
        match err {
            ureq::Error::Status(code, _) => Self::RemoteError(code),
            ureq::Error::Transport(_) => Self::NetworkError,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(_: std::io::Error) -> Self {
        Self::IOError
    }
}

pub fn retrieve(code: u32) -> Result<Vec<Trip>, Error> {
    let token: EmtApiToken = ureq::post(API_TOKEN_URL)
        .set("Content-Type", "application/json")
        .send_string(r#"{"userTypeId":1,"languageId":1,"deviceTypeId":1,"tokenDevice":""}"#)?
        .into_json()?;

    // TODO: into_json() fails because the API endpoint returns ill-formated JSON

    println!("{}", *token);

    let api_res: Vec<EmtApiRoute> = {
        let path = format!("https://www.emtpalma.cat/maas/api/v1/agency/stops/{}/timestr", code);
        let bearer = format!("Bearer {}", *token);

        ureq::get(&path)
            .set("Authorization", &bearer)
            .call()?
            .into_json()?
    };

    let mut trips: Vec<Trip> = api_res.into_iter().flat_map(EmtApiRoute::to_trips).collect();

    trips.sort_unstable_by_key(|x: &Trip| x.time);
    Ok(trips)
}
