# Thème Doctor Who — plan de réalisation

## Intention

Ajouter un thème Doctor Who sélectionnable dans le menu, en conservant le mode Noël. L'application doit rester discrète sur un bureau de travail et masquer ses effets sur chaque écran utilisé en plein écran.

## Ambiance temporelle

Le thème Doctor Who remplace les flocons et leur accumulation par un vortex temporel : particules bleues, cyan et blanches en orbite lente, avec de courtes traînées lumineuses. L'intensité garde les choix Aucune, Légère, Normale et Forte. Il n'y a pas de tas sur les fenêtres ou la barre des tâches.

État actuel : le sélecteur de thème, l'effet de particules, les apparitions animées du TARDIS et de K9, et leurs commandes manuelles sont implémentés. Les scènes du village, les activités du Père Noël et les restes de neige ne sont pas dessinés dans ce thème ; ils restent mémorisés pour retrouver le mode Noël tel qu'il était.

## Personnages et apparitions à créer

### Docteurs

Prévoir une série de petites illustrations cohérentes et lisibles à l'échelle de la barre des tâches : Docteurs 1 à 15, ainsi que le Docteur de la Guerre et le Docteur Fugitive. Les silhouettes doivent se distinguer par les vêtements, la coiffure et les accessoires emblématiques, sans dépendre de détails de visage minuscules.

### Compagnons

- K9 : patrouille déjà implémentée sur la barre des tâches, avec commande manuelle. L'interaction avec un Docteur viendra avec les personnages.
- Le TARDIS : arrivée avec flash bleu, présence courte, puis départ dans le vortex. Il doit être l'apparition centrale du thème.

### Ennemis et clins d'œil

Priorité aux Daleks, Cybermen, Anges Pleureurs et Silence. Autres apparitions possibles ensuite : Sontariens, Judoon, Ood, Vashta Nerada ou le Maître.

- Les Daleks peuvent patrouiller et s'arrêter pour une courte bulle.
- Les Cybermen peuvent traverser en marche régulière.
- Les Anges Pleureurs peuvent changer de pose uniquement lorsque leur écran est masqué ou qu'on change de fenêtre ; ce sera une règle de mise en scène, pas du suivi du regard.
- Le Silence peut disparaître lors d'un changement de fenêtre puis réapparaître ailleurs.

## Ordre de réalisation

1. Stabiliser le choix de thème et l'ambiance du vortex sans modifier le mode Noël.
2. Ajouter le TARDIS et K9 comme premières apparitions animées — terminé.
3. Ajouter un sous-ensemble de Docteurs bien reconnaissables, puis compléter la collection.
4. Ajouter les ennemis avec une fréquence faible et des apparitions brèves.
5. Ajouter des réglages propres au thème seulement si les premières illustrations montrent qu'ils sont utiles.

## Direction visuelle

Illustrations lisses et modernes, cohérentes avec les sprites existants ; pas de pixel art ni de personnages dessinés par primitives géométriques dans le code. Les images doivent avoir un fond transparent et une pose lisible en petit. Pour les compositions sur la barre des tâches, garder des groupes de scènes espacés avec des zones vides.
