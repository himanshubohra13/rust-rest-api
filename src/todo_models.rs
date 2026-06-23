use chrono::{Utc, DateTime};


enum Status{
    Pending,
    InProgress,
    Blocked,
    Completed
}

enum Priority{
    Low,
    Medium,
    High
}


pub(crate) struct Todos{
    id: String,
    title: String,
    description: String,
    status: String,
    priority: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    deleted: bool
}