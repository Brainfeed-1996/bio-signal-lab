# Architecture

## Vue d'ensemble

Bio Signal Lab est une architecture distribuée modulaire basée sur un backend Rust haute performance, un frontend React temps-réel, et un stockage série temporelle optimisé.

## Composants

### 1. signal-core (bibliothèque Rust)

Responsable de l'ensemble du traitement de signal :
- **filters.rs** : Filtres Butterworth, Savitzky-Golay
- **features.rs** : Extraction de features temps et fréquence
- **transform.rs** : FFT, spectrogrammes
- **segmentation.rs** : Fenêtres glissantes avec chevauchement
- **event_detection.rs** : Détection d'événements par seuils adaptatifs
- **preprocessing.rs** : Normalisation, rééchantillonnage, notch
- **io.rs** : Chargement CSV/EDF

### 2. api-server (serveur HTTP/WS)

- Axum 0.8 avec WebSocket
- Connexion PostgreSQL via sqlx
- Cache Redis
- In-memory signal store pour le dev
- Pipeline orchestration

### 3. Frontend React

- Dashboard monitoring
- Visualisation signaux (D3)
- Annotation manuelle
- Éditeur de pipeline

## Flux de données

1. Ingestion → stockage PostgreSQL hypertable
2. Pipeline → traitement par signal-core
3. Résultats → Redis cache + PostgreSQL
4. Visualisation → WebSocket streaming

## ADRs

- Rust pour le calcul intensif (performance + sécurité)
- TimescaleDB pour les séries temporelles
- WebSocket pour la visualisation temps-réel
- Workspace Cargo pour la modularité
