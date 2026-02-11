# Mini Git en Rust — Implémentation Partielle

Ce projet est une implémentation partielle de Git en Rust. Il reproduit le comportement de plusieurs commandes Git bas niveau en manipulant directement les objets `.git`.

---

## Prérequis

Avoir Rust et Cargo installés :

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Vérifier l'installation :

```bash
rustc --version
cargo --version
```

---

## Compilation du projet

Depuis la racine du projet (où se trouve `Cargo.toml`) :

```bash
cargo build --release
```

Le binaire compilé sera disponible dans `./target/release/your_program`.

Pour compiler et exécuter directement sans passer par le binaire :

```bash
cargo run -- <commande> [arguments]
```

---

## Commandes disponibles

### `init` — Initialiser un dépôt Git

Crée la structure de base d'un dépôt `.git` (répertoires `objects`, `refs`, et fichier `HEAD`).

```bash
./target/release/your_program init
```

Résultat attendu :
```
Initialized git directory
```

Arborescence créée :
```
.git/
├── HEAD          → ref: refs/heads/main
├── objects/
└── refs/
```

---

### `cat-file -p` — Lire le contenu d'un objet blob

Affiche le contenu décompressé d'un objet Git à partir de son hash SHA1.

```bash
./target/release/your_program cat-file -p <sha1>
```

**Exemple :**

```bash
./target/release/your_program cat-file -p 3b18e512dba79e4c8300dd08aeb37f8e728b8dad
```

Le SHA correspond au chemin `.git/objects/3b/18e512dba79e4c8300dd08aeb37f8e728b8dad`.

---

### `hash-object -w` — Créer un objet blob à partir d'un fichier

Calcule le hash SHA1 d'un fichier, crée un objet blob compressé (zlib) et l'écrit dans `.git/objects/`.

```bash
./target/release/your_program hash-object -w <fichier>
```

**Exemple :**

```bash
echo "hello world" > test.txt
./target/release/your_program hash-object -w test.txt
```

Résultat attendu (le hash SHA1 du contenu) :
```
3b18e512dba79e4c8300dd08aeb37f8e728b8dad
```

---

### `ls-tree --name-only` — Lister le contenu d'un arbre Git

Affiche les noms des entrées d'un objet tree (fichiers et dossiers) à partir de son hash SHA1.

```bash
./target/release/your_program ls-tree --name-only <sha1>
```

**Exemple :**

```bash
./target/release/your_program ls-tree --name-only 26bb3c88cdc7481f97078068df2e3a8765a16eaa
```

Résultat attendu (un nom par ligne) :
```
Makefile
README.md
src/
```

---

### `write-tree` — Créer un objet tree depuis le répertoire courant

Parcourt récursivement le répertoire courant, crée les objets blobs pour chaque fichier, construit les objets tree correspondants, et retourne le SHA1 du tree racine. Le dossier `.git` est automatiquement ignoré.

```bash
./target/release/your_program write-tree
```

Résultat attendu (le hash SHA1 du tree racine) :
```
4b825dc642cb6eb9a060e54bf8d69288fbee4904
```

---

## Exemple de workflow complet

```bash
# 1. Initialiser un repo
./target/release/your_program init

# 2. Créer un fichier et en faire un blob
echo "Mon fichier" > fichier.txt
./target/release/your_program hash-object -w fichier.txt
# → ex: abc1234...

# 3. Relire le contenu du blob
./target/release/your_program cat-file -p abc1234...

# 4. Créer un tree depuis le répertoire courant
./target/release/your_program write-tree
# → ex: def5678...

# 5. Lister le contenu de ce tree
./target/release/your_program ls-tree --name-only def5678...
```

---

## Notes techniques

- Les objets sont stockés au format Git standard : `<type> <taille>\0<contenu>` compressé en zlib.
- Les hashes SHA1 sont calculés sur le contenu brut (header + données).
- Les modes de fichiers supportés sont `100644` (fichier normal) et `100755` (exécutable) sur Unix, et `100644` uniquement sur Windows.
- Les entrées d'un tree sont triées par nom, conformément aux spécifications Git.