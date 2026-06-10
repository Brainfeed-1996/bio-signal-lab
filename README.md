# Bio Signal Lab

Plateforme complète de traitement et d'analyse de signaux physiologiques et de séries temporelles, construite avec Rust, TypeScript et Python.

## Architecture

```
┌──────────────────┐    ┌──────────────────────────────────────────┐
│   Frontend (TS)  │────│         Backend (Rust + Axum)           │
│   localhost:3000 │    │         localhost:8080                  │
└──────────────────┘    └──────────────────────────────────────────┘
                                 │
                    ┌────────────┼────────────┐
                    │            │            │
               ┌────────┐   ┌────────┐   ┌────────┐
               │Timescale│   │ Redis  │   │  API   │
               │   DB   │   │ cache  │   │Python  │
               │5432   │   │6379   │   │bindings│
               └────────┘   └────────┘   └────────┘
```

## Stack technique

- **Backend** : Rust (workspace), Axum, Tokio, sqlx, Redis
- **Signal Core** : rustfft, statrs, ndarray, wavelets
- **Frontend** : React 18, TypeScript, Vite, Tailwind CSS, D3.js
- **Python** : pyo3, numpy, scipy, Jupyter
- **Infrastructure** : Docker Compose, TimescaleDB, PostgreSQL, Redis

## Démarrage rapide

```bash
# 1. Cloner le dépôt
git clone https://github.com/your-org/bio-signal-lab.git
cd bio-signal-lab

# 2. Copier la configuration
cp .env.example .env

# 3. Démarrer l'ensemble des services
make up

# 4. Accéder à l'application
# Frontend : http://localhost:3000
# API     : http://localhost:8080
# Jupyter : http://localhost:8888
```

## Endpoints API

- `GET  /health` - Vérification de l'état du service
- `POST /api/v1/signals` -Ingérer un signal
- `GET  /api/v1/signals` -Lister les signaux
- `GET  /api/v1/signals/{id}` -Récupérer un signal
- `GET  /api/v1/features/{id}` -Extraire les features
- `POST /api/v1/pipeline/run` -Exécuter un pipeline

## Documentation

- [Architecture](docs/architecture.md)
- [API](docs/api.md)
- [Déploiement](docs/deployment.md)
- [Roadmap](docs/roadmap.md)
- [Tradeoffs](docs/tradeoffs.md)
- [Contribution](CONTRIBUTING.md)

## Licence

MIT
