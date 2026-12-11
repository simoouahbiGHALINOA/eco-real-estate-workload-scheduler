# Deployment

## Build

```powershell
cargo build --release
cargo test
```

## Run

```powershell
cargo run
```

## Container

```powershell
docker build -t eco-real-estate-workload-scheduler:local .
docker run --rm  --env-file .env.example eco-real-estate-workload-scheduler:local
```

Use a secret manager for `ECO_API_KEY`. Configure persistent storage at
`ECO_DATA_DIR` for repositories that persist state.
