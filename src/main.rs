use ax_index::{
    extract::{Query, State},
    response::Html,
    routing::get,
    Json, Router,
};
use axum as ax_index;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::BufReader;
use std::sync::Arc;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
struct InvertedIndex {
    map: HashMap<String, HashSet<String>>,
}

#[derive(Deserialize)]
struct SearchParams {
    q: String,
}

#[derive(Serialize)]
struct SearchResponse {
    word: String,
    found_in: Vec<String>,
    count: usize,
}

#[tokio::main]
async fn main() {
    let index_file = "index.json";
    let index_data = load_index(index_file).expect("No se encontró index.json");
    let shared_state = Arc::new(index_data);

    let app = Router::new()
        .route("/", get(home_handler)) // Página principal (HTML)
        .route("/search", get(search_handler)) // API (JSON)
        .with_state(shared_state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("🚀 [NEXORA UI] Panel de control en: http://127.0.0.1:3000");
    ax_index::serve(listener, app).await.unwrap();
}

// Handler para la interfaz visual
async fn home_handler() -> Html<&'static str> {
    Html(r#"
        <!DOCTYPE html>
        <html>
        <head>
            <title>Nexora Search Engine</title>
            <style>
                body { font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif; background: #1a1a1a; color: white; display: flex; flex-direction: column; align-items: center; padding-top: 100px; }
                h1 { color: #00ffa3; }
                .search-box { background: #333; padding: 20px; border-radius: 15px; box-shadow: 0 10px 30px rgba(0,0,0,0.5); }
                input { padding: 12px; width: 300px; border-radius: 5px; border: none; outline: none; }
                button { padding: 12px 20px; background: #00ffa3; border: none; border-radius: 5px; cursor: pointer; font-weight: bold; }
                #results { margin-top: 30px; width: 400px; }
                .result-item { background: #444; padding: 10px; margin-bottom: 5px; border-left: 4px solid #00ffa3; border-radius: 3px; }
            </style>
        </head>
        <body>
            <h1>Nexora Engine 🦀</h1>
            <div class="search-box">
                <input type="text" id="query" placeholder="¿Qué buscas, Robles?">
                <button onclick="doSearch()">Buscar</button>
            </div>
            <div id="results"></div>

            <script>
                async fn doSearch() {
                    const q = document.getElementById('query').value;
                    const res = await fetch(`/search?q=${q}`);
                    const data = await res.json();
                    const container = document.getElementById('results');
                    container.innerHTML = '';
                    
                    if (data.count > 0) {
                        data.found_in.forEach(file => {
                            container.innerHTML += `<div class="result-item">📄 Encontrado en: ${file}</div>`;
                        });
                    } else {
                        container.innerHTML = '<p>No se encontró nada.</p>';
                    }
                }
            </script>
        </body>
        </html>
    "#)
}

async fn search_handler(
    State(index): State<Arc<InvertedIndex>>,
    Query(params): Query<SearchParams>,
) -> Json<SearchResponse> {
    let query_word = params.q.to_lowercase();
    let results = match index.map.get(&query_word) {
        Some(files) => files.iter().cloned().collect(),
        None => Vec::new(),
    };
    Json(SearchResponse { word: query_word, count: results.len(), found_in: results })
}

fn load_index(filename: &str) -> Result<InvertedIndex, std::io::Error> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    let index = serde_json::from_reader(reader)?;
    Ok(index)
}
