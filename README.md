# HMS Storage Service

Rust storage service for HMS uploads and signed file delivery.

## What it does

- Accepts authenticated internal uploads from HMS backends
- Stores file bytes on local disk
- Stores file metadata in MongoDB
- Issues short-lived signed URLs for browser reads
- Streams file bytes for internal server-to-server consumers

## Run

```bash
cp .env.example .env
make run
```

## Core routes

- `POST /internal/v1/files`
- `POST /internal/v1/files/sign`
- `GET /internal/v1/files/:file_id/content`
- `GET /v1/files/:file_id`
- `DELETE /internal/v1/files/:file_id`
- `GET /health`

