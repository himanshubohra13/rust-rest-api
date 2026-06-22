use axum::{Json,debug_handler};



#[derive(Debug, serde::Serialize,serde::Deserialize)]
pub struct Vehicle{
    manufacture: String,
    model: String,
    year: u32,
    id: Option<String>
}

#[debug_handler]
pub async fn vehicle_get() -> Json<Vehicle>{
    Json::from(
    Vehicle {
        manufacture: String::from("Dodge"),
        model: "RAM 150".to_string(),
        year: 2021,
        id: Some(uuid::Uuid::new_v4().to_string())
    }
)
}

pub async fn vehicle_post(Json(mut v): Json<Vehicle>) -> Json<Vehicle> {
    v.id = Some(uuid::Uuid::new_v4().to_string());
    Json::from(v)
}

