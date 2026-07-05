use chrono::{DateTime, NaiveDateTime, Utc};
use uuid;
use strum::EnumString;
use strum::Display;

#[derive(Debug,serde::Serialize,serde::Deserialize,Clone,Copy, PartialEq, Eq, Hash, EnumString,Display)] 
pub enum Status{
    Pending,
    InProgress,
    Blocked,
    Completed
}

#[derive(Debug,serde::Serialize,serde::Deserialize,Clone,Copy, PartialEq, Eq, Hash,EnumString,Display)] 
pub enum Priority{
    Low,
    Medium,
    High
}



#[derive(Debug,serde::Serialize,serde::Deserialize)]
pub struct Todos{
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: Status,
    pub priority: Priority,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted: bool
}

impl Todos{
    pub fn new( title:String, description:String, status:Status, priority:Priority) -> Todos{
        Todos{
            id: uuid::Uuid::new_v4().to_string(),
            title,
            description,
            status,
            priority,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            deleted: false
        }
    }
    pub fn from_row(
        id: String,
        title: String,
        description: String,
        status: Status,
        priority: Priority,
        created_at: &str,
        updated_at: &str,
        deleted: bool,
    ) -> Todos {
        let parse_dt = |s: &str| {
            DateTime::from_naive_utc_and_offset(
                NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S")
                    .unwrap_or_default(),
                Utc,
            )
        };
        Todos {
            id,
            title,
            description,
            status,
            priority,
            created_at: parse_dt(created_at),
            updated_at: parse_dt(updated_at),
            deleted,
        }
    }

    // pub fn update_todo(
    //     id: String,
    //     title: String,
    //     description: String,
    //     status:Status,
    //     priority: Priority,
    //     updated
    // ) -> Todos{

    // }
}


#[derive(Debug,serde::Serialize,serde::Deserialize)]
pub struct CreateTodo{
    pub title:String,
    pub description:String,
    pub status:Status,
    pub priority:Priority
}
#[derive(Debug,serde::Serialize,serde::Deserialize)]
pub struct PatchTodo{
    pub title: Option<String>,
    pub description:  Option<String>,
    pub status:  Option<Status>,
    pub priority: Option<Priority>,
    pub deleted: Option<bool>
}

#[derive(Debug,serde::Serialize,serde::Deserialize)]
pub struct PutTodo{
    pub title:String,
    pub description:String,
    pub status:Status,
    pub priority:Priority,
    pub deleted: bool
}
