use crate::db::{DbState,get_todos, create_todo, get_todo,delete_todo, update_todo, patch_todo};
use crate::models::{CreateTodo, PatchTodo, PutTodo, Todos};
use axum::extract::State;
use axum::response::IntoResponse;
use axum::{Json, debug_handler};
use axum::{extract::{Path}};
use axum::http::StatusCode;
use serde_json::json;

#[debug_handler]
pub async  fn get_todos_route(State(db):State<DbState>) -> impl IntoResponse{
    let todos = get_todos(db).await;

    match todos{
        Ok(todo)=>{
            (StatusCode::OK,  Json(json!({ "data": todo })))
        }
        Err(_) => {
            (StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "message": "something went wrong" })))
        }
    }
}
#[debug_handler]
pub async fn create_todo_route(State(db):State<DbState>, Json(todo):Json<CreateTodo>) -> impl IntoResponse {
    let todo = Todos::new(
        todo.title,
        todo.description,
        todo.status,
        todo.priority
    );
    let create_todo = create_todo(db, todo).await;
    match create_todo{
        Ok(todo) => (
    StatusCode::CREATED,
    Json(json!({ "data": todo }))
),
        Err(_) => {
            (StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "message": "something went wrong" })))
        }
 }
    
}

pub async fn get_todo_route(State(db): State<DbState>, Path(id):Path<String>)-> impl IntoResponse{
    let todo = get_todo(db, id).await;
    match todo{
        Ok(value)=>{
            (StatusCode::OK,Json(json!({"data":value})))
        }
        Err(_)=>{
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"message":"Something went wrong"})))
        }
    }
}

pub async fn delete_todo_route(State(db):State<DbState>, Path(id):Path<String>)-> impl IntoResponse{
    let is_deleted = delete_todo(db,id).await;

    match is_deleted{
        Ok(_)=>{

            StatusCode::NO_CONTENT
        }
        Err(_)=>{
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }

}

#[debug_handler]
pub async fn update_todo_route(State(db):State<DbState>, Path(id):Path<String>, Json(todo):Json<PutTodo>) -> impl IntoResponse{

    let todo = update_todo(db, id, todo).await;
    match todo {
        Ok(value)=>{
            (StatusCode::OK, Json(json!({"data":value})))
        }
        Err(_) =>{
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"message":"Something went wrong"})))
        }
    }


}



pub async fn patch_todo_route(State(db):State<DbState>, Path(id):Path<String>, Json(todo):Json<PatchTodo>) -> impl IntoResponse{ 

    let todo = patch_todo(db, id, todo).await;

     match todo {
        Ok(value)=>{
            (StatusCode::OK, Json(json!({"data":value})))
        }
        Err(_) =>{
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"message":"Something went wrong"})))
        }
    }

}
