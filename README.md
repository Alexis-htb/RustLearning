# 🦀 Mon Projet Rust - Apprentissage & Concepts

Bienvenue dans mon premier projet d'exploration du langage **Rust**. Ce dépôt regroupe les concepts fondamentaux que j'ai appris, structurés de manière modulaire.

## 🚀 Fonctionnalités
Ce projet met en œuvre plusieurs piliers de Rust :
- **Ownership & Borrowing** : Gestion de la mémoire sans Garbage Collector via les références mutables (`&mut`) et immuables (`&`).
- **Pattern Matching** : Utilisation intensive de `match` pour la gestion des enums et des erreurs.
- **Gestion des Erreurs** : Utilisation du type `Result<T, E>` pour éviter les crashs à l'exécution.
- **Modularité** : Séparation du code en plusieurs modules (`maths`, `enums`, `structure`).
- **Gestion de Paquets** : Intégration de dépendances externes via **Cargo** (ex: `colored`).

## 📂 Structure du projet
**src/**  
├── main.rs       # Point d'entrée du programme  
├── errors.rs     # Fonctions de calcul et gestion du type Result  
├── enums.rs      # Définition des énumérations (Commandes restaurant)  
├── structure.rs  # Modèles de données (Utilisateur) et implémentations  
└── traits.rs     # (En cours) Traits personnalisés pour le polymorphisme

## 📦 Dépendances

* colored : Pour un affichage stylisé dans le terminal.

## 🛠️ Installation & Utilisation

### Prérequis
Vous devez avoir installé **Rust** et **Cargo**. Si ce n'est pas le cas, rendez-vous sur [rustup.rs](https://rustup.rs/).

### Compilation et Lancement
1. Clonez le dépôt :
   ```bash
   git clone (https://github.com/Alexis-htb/RustLearning.git)
   cd RustLearning
2. Compilez et lancez le projet en une seule commande :
   ```bash
   cargo run
