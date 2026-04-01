# Nexora Search Engine - Motor de Busqueda de Alto Rendimiento

Nexora Search Engine es un microservicio de busqueda ultrarrapido desarrollado en Rust. Utiliza un sistema de indice invertido con procesamiento paralelo para indexar grandes volumenes de texto en milisegundos, exponiendo una API robusta y una interfaz web moderna.



## Caracteristicas Principales

- **Procesamiento Paralelo:** Implementacion de Rayon para indexacion masiva utilizando el 100% de los nucleos del CPU.
- **Concurrencia Segura:** Arquitectura basada en Arc<Mutex<T>> para permitir el acceso multi-hilo sin condiciones de carrera.
- **Persistencia de Datos:** Serializacion y deserializacion eficiente en formato JSON mediante Serde.
- **Backend Asincrono:** Servidor HTTP construido con Axum y el runtime Tokio para manejar miles de conexiones simultaneas.
- **Interfaz Web Reactiva:** UI minimalista que consume la API de forma asincrona (AJAX).

## Arquitectura del Sistema

```mermaid
graph TD
    A[Directorios de Documentos .txt] -->|Lectura Paralela| B(Motor Rust)
    B -->|Tokenizacion| C{Palabra Unica?}
    C -->|Si| D[Inverted Index - HashMap]
    D -->|Persistencia| E[Archivo index.json]
    
    subgraph Servidor Web
    F[Peticion HTTP] --> G(Axum + Tokio)
    G -->|Consulta Segura| D
    D -->|Respuesta JSON| H[Interfaz de Usuario]
    end
