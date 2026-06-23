use async_std::sync::{Arc,Mutex};
use sqlite::{Connection, State};
use std::{error::Error, vec};
use crate::todo_models::Todos;






type DbState = Arc<Mutex<Connection>>;

pub fn init_db()-> Result<DbState, sqlite::Error>{
    let connection = sqlite::open("todo.db").unwrap();
    Ok(Arc::new(Mutex::new(connection)))
}

// fn get_todos() -> Result<Vec<Todos>, sqlite::Error> {

// }
