
use std::sync::{Arc, Mutex};
use sqlite::{Connection};
use crate::models::{ PatchTodo, Priority, PutTodo, Status, Todos};
use std::str::FromStr;






pub type DbState = Arc<Mutex<Connection>>;

pub fn init_db()-> Result<DbState, sqlite::Error>{
    let connection = sqlite::open("todo.db").unwrap();
    Ok(Arc::new(Mutex::new(connection)))
}

pub async fn get_todos(db:DbState) -> Result<Vec<Todos>, sqlite::Error> {
    let query ="Select * from todo;";
    let mut todos = Vec::new();

    let connection = db.lock().unwrap();

    connection.iterate(query, |pairs|{
        let todo = Todos::from_row(
            pairs[0].1.unwrap_or("").to_string(),
            pairs[1].1.unwrap_or("").to_string(),
            pairs[2].1.unwrap_or("").to_string(),
            Status::from_str(pairs[3].1.unwrap_or("Pending")).unwrap_or(Status::Pending),
            Priority::from_str(pairs[4].1.unwrap_or("Low")).unwrap_or(Priority::Low),
            pairs[5].1.unwrap_or("1970-01-01 00:00:00"),
            pairs[6].1.unwrap_or("1970-01-01 00:00:00"),
            pairs[7].1.unwrap_or("0") == "1",
        );

    todos.push(todo);
        
        true
    }).unwrap();

    Ok(todos)

}

pub async fn create_todo(db:DbState,todo:Todos) -> Result<Todos, sqlite::Error>{
     let query: &str = "INSERT INTO todo (id, title, description, status, priority, created_at, updated_at, deleted) VALUES (:id, :title, :description, :status, :priority, :created_at, :updated_at, :deleted);";

    let connection = db.lock().unwrap();
    let mut statement = connection.prepare(query).unwrap();

    // 1. Allocate strings into variables so they live long enough
    let status_str = format!("{:?}", todo.status);
    let priority_str = format!("{:?}", todo.priority);
    let created_str = todo.created_at.format("%Y-%m-%d %H:%M:%S").to_string();
    let updated_str = todo.updated_at.format("%Y-%m-%d %H:%M:%S").to_string();
    let deleted_str = if todo.deleted { "1" } else { "0" };

    // 2. Bind the values safely using string slices
    statement.bind((":id", todo.id.as_str())).unwrap();
    statement.bind((":title", todo.title.as_str())).unwrap();
    statement.bind((":description", todo.description.as_str())).unwrap();
    statement.bind((":status", status_str.as_str())).unwrap();
    statement.bind((":priority", priority_str.as_str())).unwrap();
    statement.bind((":created_at", created_str.as_str())).unwrap();
    statement.bind((":updated_at", updated_str.as_str())).unwrap();
    statement.bind((":deleted", deleted_str)).unwrap(); 
   
    // 3. Actually execute the statement in the database
    statement.next().unwrap();

    Ok(todo)

}


pub async fn get_todo(db: DbState, id: String) -> Result<Todos, sqlite::Error> {
    let query: &str = "SELECT * FROM todo WHERE id = :id LIMIT 1";
    let connection = db.lock().unwrap();
    let mut statement = connection.prepare(query).unwrap();
    statement.bind((":id", id.as_str())).unwrap();

    match statement.next().unwrap() {
        sqlite::State::Row => {
            let id = statement.read::<String, _>("id")?;
            let title = statement.read::<String, _>("title")?;
            let description = statement.read::<String, _>("description")?;
            let status = Status::from_str(
                &statement.read::<String, _>("status").unwrap_or_else(|_| "Pending".to_string())
            ).unwrap_or(Status::Pending);
            let priority = Priority::from_str(
                &statement.read::<String, _>("priority").unwrap_or_else(|_| "Low".to_string())
            ).unwrap_or(Priority::Low);
            let created_at = statement.read::<String, _>("created_at").unwrap_or_else(|_| "1970-01-01 00:00:00".to_string());
            let updated_at = statement.read::<String, _>("updated_at").unwrap_or_else(|_| "1970-01-01 00:00:00".to_string());
            let deleted = statement.read::<i64, _>("deleted").unwrap_or(0) == 1;

            Ok(Todos::from_row(id, title, description, status, priority, &created_at, &updated_at, deleted))
        }
        sqlite::State::Done => Err(sqlite::Error {
            code: None,
            message: Some("Todo not found".to_string()),
        }),
    }
}


pub async fn delete_todo(db:DbState,id:String)->Result<bool,sqlite::Error>{
    let query = String::from("Delete from todo where id = :id");
    let connection = db.lock().unwrap();
    let mut statement = connection.prepare(query.as_str()).unwrap();

    statement.bind((":id", id.as_str())).unwrap();

    match statement.next().unwrap() {
        sqlite::State::Done => Ok(true),
        sqlite::State::Row => Ok(false),
    }
}

pub async fn update_todo(db: DbState, id: String, todo: PutTodo) -> Result<Todos, sqlite::Error> {
    let query: &str = "UPDATE todo SET title = :title, description = :description, priority = :priority, status = :status, deleted = :deleted, updated_at = :updated_at WHERE id = :id";

    let connection = db.lock().unwrap();
    let mut statement = connection.prepare(query).unwrap();

    let updated_at = chrono::Utc::now();
    let updated_at_str = updated_at.format("%Y-%m-%d %H:%M:%S").to_string();
    let priority_str = todo.priority.to_string();
    let status_str = todo.status.to_string();

    statement.bind((":title", todo.title.as_str())).unwrap();
    statement.bind((":description", todo.description.as_str())).unwrap();
    statement.bind((":priority", priority_str.as_str())).unwrap();
    statement.bind((":status", status_str.as_str())).unwrap();
    statement.bind((":deleted", if todo.deleted { "1" } else { "0" })).unwrap();
    statement.bind((":updated_at", updated_at_str.as_str())).unwrap();
    statement.bind((":id", id.as_str())).unwrap();

    match statement.next() {
        Ok(sqlite::State::Done) => {
            // fetch the updated row and return it
            let fetch_query = "SELECT * FROM todo WHERE id = :id LIMIT 1";
            let mut fetch = connection.prepare(fetch_query).unwrap();
            fetch.bind((":id", id.as_str())).unwrap();

            match fetch.next().unwrap() {
                sqlite::State::Row => {
                    let id = fetch.read::<String, _>("id")?;
                    let title = fetch.read::<String, _>("title")?;
                    let description = fetch.read::<String, _>("description")?;
                    let status = Status::from_str(
                        &fetch.read::<String, _>("status").unwrap_or_else(|_| "Pending".to_string())
                    ).unwrap_or(Status::Pending);
                    let priority = Priority::from_str(
                        &fetch.read::<String, _>("priority").unwrap_or_else(|_| "Low".to_string())
                    ).unwrap_or(Priority::Low);
                    let created_at = fetch.read::<String, _>("created_at").unwrap_or_else(|_| "1970-01-01 00:00:00".to_string());
                    let updated_at = fetch.read::<String, _>("updated_at").unwrap_or_else(|_| "1970-01-01 00:00:00".to_string());
                    let deleted = fetch.read::<i64, _>("deleted").unwrap_or(0) == 1;

                    Ok(Todos::from_row(id, title, description, status, priority, &created_at, &updated_at, deleted))
                }
                sqlite::State::Done => Err(sqlite::Error {
                    code: None,
                    message: Some("Todo not found after update".to_string()),
                }),
            }
        }
        Ok(sqlite::State::Row) => Err(sqlite::Error {
            code: None,
            message: Some("Unexpected row returned from UPDATE".to_string()),
        }),
        Err(e) => Err(e),
    }
}

pub async fn patch_todo(db: DbState, id: String, todo: PatchTodo) -> Result<Todos, sqlite::Error> {
    let mut set_clauses: Vec<&str> = Vec::new();
    let mut title_val: Option<String> = None;
    let mut description_val: Option<String> = None;
    let mut status_val: Option<String> = None;
    let mut priority_val: Option<String> = None;
    let mut deleted_val: Option<&str> = None;

    if let Some(title) = todo.title {
        set_clauses.push("title = :title");
        title_val = Some(title);
    }
    if let Some(description) = todo.description {
        set_clauses.push("description = :description");
        description_val = Some(description);
    }
    if let Some(status) = todo.status {
        set_clauses.push("status = :status");
        status_val = Some(status.to_string());
    }
    if let Some(priority) = todo.priority {
        set_clauses.push("priority = :priority");
        priority_val = Some(priority.to_string());
    }
    if let Some(deleted) = todo.deleted {
        set_clauses.push("deleted = :deleted");
        deleted_val = Some(if deleted { "1" } else { "0" });
    }

    if set_clauses.is_empty() {
        return Err(sqlite::Error {
            code: None,
            message: Some("No fields provided to update".to_string()),
        });
    }

    set_clauses.push("updated_at = :updated_at");
    let updated_at_str = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

    let query = format!(
        "UPDATE todo SET {} WHERE id = :id",
        set_clauses.join(", ")
    );

    let connection = db.lock().unwrap();
    let mut statement = connection.prepare(query.as_str()).unwrap();

    if let Some(ref v) = title_val        { statement.bind((":title", v.as_str())).unwrap(); }
    if let Some(ref v) = description_val  { statement.bind((":description", v.as_str())).unwrap(); }
    if let Some(ref v) = status_val       { statement.bind((":status", v.as_str())).unwrap(); }
    if let Some(ref v) = priority_val     { statement.bind((":priority", v.as_str())).unwrap(); }
    if let Some(v) = deleted_val          { statement.bind((":deleted", v)).unwrap(); }
    statement.bind((":updated_at", updated_at_str.as_str())).unwrap();
    statement.bind((":id", id.as_str())).unwrap();

    match statement.next() {
        Ok(sqlite::State::Done) => {
            let fetch_query = "SELECT * FROM todo WHERE id = :id LIMIT 1";
            let mut fetch = connection.prepare(fetch_query).unwrap();
            fetch.bind((":id", id.as_str())).unwrap();

            match fetch.next().unwrap() {
                sqlite::State::Row => {
                    let id = fetch.read::<String, _>("id")?;
                    let title = fetch.read::<String, _>("title")?;
                    let description = fetch.read::<String, _>("description")?;
                    let status = Status::from_str(
                        &fetch.read::<String, _>("status").unwrap_or_else(|_| "Pending".to_string())
                    ).unwrap_or(Status::Pending);
                    let priority = Priority::from_str(
                        &fetch.read::<String, _>("priority").unwrap_or_else(|_| "Low".to_string())
                    ).unwrap_or(Priority::Low);
                    let created_at = fetch.read::<String, _>("created_at").unwrap_or_else(|_| "1970-01-01 00:00:00".to_string());
                    let updated_at = fetch.read::<String, _>("updated_at").unwrap_or_else(|_| "1970-01-01 00:00:00".to_string());
                    let deleted = fetch.read::<i64, _>("deleted").unwrap_or(0) == 1;

                    Ok(Todos::from_row(id, title, description, status, priority, &created_at, &updated_at, deleted))
                }
                sqlite::State::Done => Err(sqlite::Error {
                    code: None,
                    message: Some("Todo not found after patch".to_string()),
                }),
            }
        }
        Ok(sqlite::State::Row) => Err(sqlite::Error {
            code: None,
            message: Some("Unexpected row returned from UPDATE".to_string()),
        }),
        Err(e) => Err(e),
    }
}
