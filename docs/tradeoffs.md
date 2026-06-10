# Tradeoffs

## Performance vs Précision

- FFT O(n log n) : compromis fréquence/résolution
- Windowing : compromis leakage/fréquenciel
- Resampling : compromis vitesse/qualité (linéaire vs spline)

## Flexibilité vs Reproductibilité

- Pipeline DAG flexible mais nécessite versioning
- Normalisation : choix méthode impact résultats
- Feature extraction : richesse vs overhead calcul

## Mémoire vs Throughput

- Chargement full signal : performance mémoire
- Streaming chunked : overhead réseau
- Cache Redis : vitesse vs cohérence

## Accuracy vs Interprétabilité

- Modèles ML : performance vs explicabilité
- Filtres numériques : phase distortion vs simple
- Features non-linéaires : richesse vs complexité

## Architecture

- Monolith Rust : simplicité déploiement vs scalabilité
- In-memory store : rapidité dev vs persistance
- SQLx compile-time checks : sécurité vs flexibilité
