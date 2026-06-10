# API Documentation

## Base URL

```
http://localhost:8080/api/v1
```

## Authentification

Header requis :
```
X-API-Key: <votre-clé>
```

## Endpoints

### Health

```
GET /health
```

Réponse :
```json
{
  "status": "ok",
  "service": "bio-signal-lab-api",
  "timestamp": "2026-01-15T10:00:00Z"
}
```

### Lister les signaux

```
GET /api/v1/signals?limit=50&offset=0&format=json
```

Réponse :
```json
{
  "signals": [...],
  "total": 42
}
```

### Ingérer un signal

```
POST /api/v1/signals
Content-Type: application/json

{
  "name": "ECG Patient 001",
  "description": "ECG 12 derivations",
  "format": "json",
  "sampleRateHz": 1000,
  "channels": ["lead1", "lead2"],
  "data": [[...], [...]]
}
```

Réponse (201) :
```json
{
  "id": "uuid",
  "name": "ECG Patient 001",
  "numChannels": 2,
  "createdAt": "2026-01-15T10:00:00Z"
}
```

### Extraire les features

```
GET /api/v1/features/{signal_id}
```

Réponse :
```json
{
  "signalId": "uuid",
  "features": [
    {
      "channel": 0,
      "channelName": "lead1",
      "features": {
        "mean": 0.02,
        "std": 1.45,
        "rms": 1.45,
        "entropy": 4.21,
        "dominantFreq": 25.5
      }
    }
  ]
}
```

### Exécuter un pipeline

```
POST /api/v1/pipeline/run

{
  "signalId": "uuid",
  "steps": [
    { "type": "filter", "config": { "cutoffLowHz": 0.5, "cutoffHighHz": 40, "order": 4 } },
    { "type": "segment", "config": { "windowSizeSamples": 512, "overlap": 128 } }
  ]
}
```

Réponse (202) :
```json
{
  "jobId": "uuid",
  "status": "pending"
}
```

### Streaming WebSocket

```
WS /ws/signals/{signal_id}
```

Message (text) :
```json
{
  "signalId": "uuid",
  "sequence": 0,
  "data": [0.1, 0.2, ...],
  "timestamp": "2026-01-15T10:00:00Z"
}
```
