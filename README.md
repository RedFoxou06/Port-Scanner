# Port Scanner

Scanner de ports TCP multithread écrit en Rust.

## Fonctionnalités

- Cible : adresse IP, nom de domaine ou URL (`https://redfoxou.dev`)
- Scan d'un port, d'une plage ou d'une liste de ports (`80`, `1-1024`, `22,80,8000-8100`)
- Scan parallèle avec nombre de threads configurable
- Délai d'attente configurable par port
- Détection du service associé aux ports courants
- Récupération de la bannière des services (`--banner`)
- Sortie en tableau ou au format JSON (`--json`)

## Utilisation

```bash
cargo run --release -- <HOST> [PORTS] [OPTIONS]
```

| Option | Description | Défaut |
|---|---|---|
| `PORTS` | Ports à scanner | `1-1024` |
| `-t, --threads` | Nombre de threads | `200` |
| `-w, --timeout` | Délai d'attente par port en millisecondes | `1000` |
| `-b, --banner` | Récupère la bannière des services ouverts | désactivé |
| `--json` | Affiche le résultat au format JSON | désactivé |

## Exemples

```bash
cargo run --release -- 127.0.0.1
cargo run --release -- 127.0.0.1 22,80,443 --banner
cargo run --release -- scanme.nmap.org 1-1000 -t 500 -w 500 --json
```

## Interface graphique

Prérequis : Node.js et Rust.

```bash
npm install
npm run dev
```

`npm run build` produit l'application installable.

## Tests

```bash
cargo test
```

## Avertissement

Ne scannez que des machines dont vous êtes propriétaire ou pour lesquelles vous avez une autorisation explicite.
