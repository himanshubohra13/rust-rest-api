

use sqlite::State;
use sqlite;
use axum::{
    routing::get,
    Router,
};
mod db;
mod todo_models;
mod todo_routes;

#[tokio::main]
async fn main() {
    let db = db::init_db().unwrap();

//     let app = Router::new().route("/", get());

//     // run our app with hyper, listening globally on port 3000
//     let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
//     axum::serve(listener, app).await.unwrap();



//     let connection = sqlite::open("todo.db").unwrap();

// //     let query = "
// //     CREATE TABLE if not exists todo (id UUID, title Text, description Text, status Text, priority text, created_at Datetime, updated_at datetime, deleted boolean);
// // ";
//     // connection.execute(query).unwrap();

//     let query = "SELECT * from todo where deleted =?";

//     let mut statement: sqlite::Statement<'_> = connection.prepare(query).unwrap();
    
//     statement.bind((1,50)).unwrap();

//     while let Ok(State::Row) = statement.next() {
//     println!("name = {}", statement.read::<String, _>("name").unwrap());
//     println!("age = {}", statement.read::<i64, _>("age").unwrap());
// }

}
