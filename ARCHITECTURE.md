# Architecture Decision Record: Shopping List Web Application

This document outlines the architecture of the Shopping List web application, a full-stack web application built entirely in Rust.

## 1. Architectural Goals and Constraints

### Goals

*   **Maintainability:** The codebase should be easy to understand, modify, and extend. The use of a single language (Rust) for both frontend and backend aims to simplify the development process.
*   **Performance:** The application should be fast and responsive. The use of Rust, WebAssembly, and a lightweight backend framework contributes to this goal.
*   **Simplicity:** The architecture should be as simple as possible while still meeting the functional requirements.

### Constraints

*   **Rust Ecosystem:** The project is constrained to using the Rust ecosystem for both frontend and backend development.
*   **Kvin for Storage:** The application must use the Kvin key-value store for data persistence.
*   **Pexels API for Images:** The application must use the Pexels API for fetching product images.

## 2. High-Level Architecture

The application follows a client-server architecture. The system is composed of three main components: a single-page application (SPA) frontend, a RESTful API backend, and a key-value data store.

### System Diagram

```
+-----------------+      +------------------+      +-----------------+
|   Web Browser   |----->|      Backend     |----->|   Kvin Store    |
| (Yew Frontend)  |      | (Axum Web Server)|      | (Data Storage)  |
+-----------------+      +------------------+      +-----------------+
        ^                        |
        |                        |
        |                        v
        |              +-----------------+
        +--------------|   Pexels API    |
                       | (Image Service) |
                       +-----------------+
```

## 3. Component Breakdown

### 3.1. Frontend (Client)

The frontend is a single-page application (SPA) built with the [Yew](https://yew.rs/) framework. It is responsible for rendering the user interface and handling user interactions.

*   **Framework:** Yew
*   **Language:** Rust (compiled to WebAssembly)
*   **Routing:** Yew Router handles client-side routing.
*   **Styling:** Tailwind CSS is used for styling the application.
*   **Build Tool:** Trunk is used to build and bundle the application.

### 3.2. Backend (Server)

The backend is a RESTful API built with the [Axum](https://github.com/tokio-rs/axum) framework. It handles the application's business logic and data persistence.

*   **Framework:** Axum
*   **Language:** Rust
*   **API:** It exposes a RESTful API for CRUD operations on shopping lists.
*   **Data Storage:** It interacts with the Kvin store to persist shopping list data.
*   **External Services:** It communicates with the Pexels API to fetch product images.

### 3.3. Data Storage

The application uses [Kvin](https://code.fbi.h-da.de/advanced-systems-programming-ws2526/y7/kvin) for data storage.

*   **Type:** Key-value store
*   **Data Format:** Shopping lists are serialized to JSON and stored as values, with a unique UUID as the key.
*   **Interaction:** The backend is the only component that interacts directly with the Kvin store.

## 4. Data Flow

1.  **User Interaction:** The user interacts with the Yew-based frontend in their web browser.
2.  **API Request:** The frontend makes an HTTP request to the backend API (e.g., to create a new shopping list).
3.  **Backend Processing:** The Axum backend receives the request, deserializes the payload, and interacts with the Kvin store to perform the requested operation.
4.  **External API Call (if needed):** If a product image is needed, the backend makes a request to the Pexels API.
5.  **API Response:** The backend sends a response (e.g., the newly created shopping list ID or a success message) back to the frontend.
6.  **UI Update:** The frontend receives the response and updates the UI to reflect the new state.

## 5. Deployment

The application is designed to be deployed as a single unit.

*   **Frontend:** The frontend is built into a set of static files (HTML, CSS, JS, WASM) using `trunk build`.
*   **Backend:** The backend is compiled into a single binary using `cargo build`.
*   **Serving:** In a production environment, the backend server is responsible for serving the static frontend files. This creates a self-contained application that can be easily deployed.

The `public` directory in the root of the project is used to store the frontend files that the backend will serve.
