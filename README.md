# Shopping List Web Application

This is a full-stack web application for creating and managing shopping lists. It's built with Rust, Axum (backend), and Yew (frontend).

## Tech Stack

*   **Backend:**
    *   [Axum](https://github.com/tokio-rs/axum): A web application framework that's ergonomic, modular, and fast.
    *   [Kvin](https://code.fbi.h-da.de/advanced-systems-programming-ws2526/y7/kvin): A key-value store for data storage.
    *   [Tokio](https://tokio.rs/): An asynchronous runtime for Rust.
    *   [Serde](https://serde.rs/): A framework for serializing and deserializing Rust data structures.
    *   [Pexels API](https://www.pexels.com/api/): For fetching images for products.
*   **Frontend:**
    *   [Yew](https://yew.rs/): A modern Rust framework for creating multi-threaded front-end web apps with WebAssembly.
    *   [Yew Router](https://yew.rs/docs/concepts/router): A routing library for Yew applications.
    *   [Trunk](https://trunkrs.dev/): A tool for building and bundling Rust WASM applications.
    *   [Tailwind CSS](https://tailwindcss.com/): A utility-first CSS framework for rapid UI development.

## Getting Started

### Prerequisites

*   **Rust:** Install Rust from [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install).
*   **Trunk:** Install Trunk with `cargo install trunk`.
*   **wasm32-unknown-unknown target:** Add the wasm32 target with `rustup target add wasm32-unknown-unknown`.
*   **Kvin:** This project depends on the local kvin crate via a Cargo git dependency. Ensure you have access to `ssh://git@code.fbi.h-da.de/advanced-systems-programming-ws2526/y7/kvin.git`.
*   **Tailwind CSS Binary:** The frontend requires the Tailwind CSS binary to be present in the `frontend/bin` directory. For more information, see the [frontend/bin/README.md](frontend/bin/README.md) file.

### Backend Setup

1.  Navigate to the `backend` directory:
    ```bash
    cd backend
    ```
2.  Create a `.env` file:
    ```bash
    touch .env
    ```
3.  Add your Pexels API key to the `.env` file:
    ```
    PEXELS_API_KEY=your_pexels_api_key
    DATA_DIR=./data
    ```
4.  Get a free API key from [https://www.pexels.com/api/](https://www.pexels.com/api/).

### Running the Application

This application can be run in two ways:

1.  **Development Mode (Frontend and Backend separately):** This is the recommended approach for development.
    *   **Run the frontend:**
        In a terminal, navigate to the `frontend` directory and run:
        ```bash
        cd frontend
        trunk serve --open
        ```
        This will open the application in your web browser at `http://localhost:8080`, you may close it.
    *   **Run the backend:**
        In another terminal, *from the root of the project*, run:
        ```bash
        cargo run -p shopping-list-backend
        ```
        The backend will be running at `http://localhost:3000` and serve the frontend files from the `public` directory.

2.  **Production-like Mode (Backend serves Frontend):** This method serves the frontend files from the backend, as it would be in a production environment.
    *   **Build the frontend:**
        Navigate to the `frontend` directory and run the following command to build the frontend and place the files in the `public` directory:
        ```bash
        cd frontend
        trunk build
        ```
    *   **Run the backend:**
        In a terminal, from the root of the project, run:
        ```bash
        cargo run -p shopping-list-backend
        ```
        The application will be available at `http://localhost:3000`.

## Building for Release

To build the application for production, you can use the `trunk build --release` command.

1.  Navigate to the `frontend` directory:
    ```bash
    cd frontend
    ```
2.  Build the application:
    ```bash
    trunk build --release
    ```
    This will create a `dist` directory with the optimised and bundled application files. To have the backend serve these files, copy the contents of the `dist` directory to the `public` directory at the root of the project.

## API Endpoints

The backend provides the following API endpoints:

*   `GET /api/health`: Health check.
*   `POST /api/kv`: Create a new shopping list.
*   `GET /api/kv/{key}`: Get a shopping list by ID.
*   `PUT /api/kv/{key}`: Update a shopping list by ID.
*   `DELETE /api/kv/{key}`: Delete a shopping list by ID.
*   `GET /api/image?query={query}`: Get an image from Pexels.
