# Déploiement

## Environnement local (Docker Compose)

```bash
# Installation
cp .env.example .env
make up

# Services
# Frontend : http://localhost:3000
# API      : http://localhost:8080
# PostgreSQL : localhost:5432
# Redis   : localhost:6379
```

## Développement backend

```bash
cargo run -p api-server
```

## Déveloiement frontend

```bash
cd frontend && npm install && npm run dev
```

## Production

### Build Docker

```bash
docker build -t bio-signal-lab/backend -f docker/Dockerfile.backend .
docker build -t bio-signal-lab/frontend -f docker/Dockerfile.frontend .
```

### Variables d'environnement

```env
DATABASE_URL=postgres://user:pass@host:5432/bio_signals
REDIS_URL=redis://host:6379
PORT=8080
RUST_LOG=info
```

### Cloud (AWS ECS / GCP Cloud Run)

- Image backend multi-stage (Dockerfile.backend)
- Image frontend statique (Dockerfile.frontend)
- Base de données managée (RDS / Cloud SQL)
- Redis managé (ElastiCache / Memorystore)
