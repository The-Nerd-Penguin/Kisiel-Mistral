# Kisiel-Mistral

Plugin PumpkinMC de compatibilité pour ajouter du kisiel polonais sous forme de nourriture et de bloc inspirés du miel.

## Recherche

Le [kisiel](https://en.wikipedia.org/wiki/Kissel) est un dessert ou une boisson épaisse préparé à partir de jus ou de purée de fruits sucrés, épaissi avec de la fécule de pomme de terre ou de maïs. Les versions poloneses les plus communes sont à la fraise, à l'agrise et à la framboise. Il peut être servi chaud ou froid, liquide ou gélifié.

Le [bloc de miel](https://minecraft.wiki/w/Honey_Block) ralentit les entités, amortit les chutes et adhère aux pistons. La [bouteille de miel](https://minecraft.wiki/w/Honey_Bottle) restaure la faim, peut être consommée même à pleine faim et retire le poison.

## Fonctionnalités

- `Kisiel aux fruits` : bouteille de miel personnalisée avec nom, description et marqueur de données persistantes.
- `Bloc de Kisiel` : bloc de miel personnalisé avec les physiques du miel vanilla.
- Consommation du Kisiel : retire le poison et ajoute Régénération I pendant 5 secondes, en plus des valeurs alimentaires de la bouteille de miel.
- Recette de nourriture sans forme : pomme + sucre + pomme de terre + bouteille en verre.
- Recette de bloc sans forme : bloc de miel + pomme + sucre + pomme de terre.
- Commandes `/kisiel food` et `/kisiel block`, avec la permission `kisiel-pumpkin:give` réservée aux opérateurs de niveau 2 par défaut.

La pomme de terre représente la fécule, car Minecraft ne possède pas d'objet fécule de pomme de terre.

## Compilation

```bash
rustup target add wasm32-wasip3
cargo build --release --target wasm32-wasip3
```

Le composant est produit dans `target/wasm32-wasip3/release/kisiel_pumpkin.wasm`. Copiez-le dans le dossier `plugins` d'un serveur PumpkinMC compatible avec `pumpkin:plugin@0.2.0` et l'API Rust `0.3.0+26.4-26.70`.

## Limites de la version compatible

L'API Rust stable consultée ne permet pas d'enregistrer de nouveaux IDs dans les registres de blocs et d'objets. Cette version utilise donc `minecraft:honey_bottle` et `minecraft:honey_block` avec des noms, des descriptions et des données personnalisées. Elle n'utilise pas de texture ou de resource pack personnalisée.

Les physiques du bloc placé sont celles du bloc de miel vanilla. Comme un état de bloc ne conserve pas les composants de l'objet placé, le bloc placé et ses drops ne peuvent pas conserver l'identité visuelle ou les données du `Bloc de Kisiel` ; c'est une limite de cette approche de compatibilité, pas d'un enregistrement de vrai nouveau bloc.

## Vérifications

```bash
cargo fmt --check
cargo test --target x86_64-unknown-linux-gnu
cargo check --release --target wasm32-wasip3
```

Un test en jeu sur PumpkinMC reste nécessaire pour valider le chargement du composant, les recettes et le timing de l'événement de consommation.
