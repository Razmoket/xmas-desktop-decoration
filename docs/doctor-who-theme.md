# Thème Doctor Who — plan de réalisation

## Intention

Ajouter un thème Doctor Who sélectionnable dans le menu, en conservant le mode Noël. L'application doit rester discrète sur un bureau de travail et masquer ses effets sur chaque écran utilisé en plein écran.

## Ambiance temporelle

Le thème Doctor Who remplace les flocons et leur accumulation par un vortex temporel : particules bleues, cyan et blanches en orbite lente, avec de courtes traînées lumineuses. L'intensité garde les choix Aucune, Légère, Normale et Forte. Il n'y a pas de tas sur les fenêtres ou la barre des tâches.

État actuel : le sélecteur de thème, le vortex, les apparitions du TARDIS et de K9, les rencontres aléatoires ou manuelles des quatre ennemis principaux, et les Docteurs 1 à 15 avec le Docteur de la Guerre et le Docteur Fugitive sont implémentés. Le menu permet de régler la fréquence et de couper les apparitions automatiques tout en gardant les commandes manuelles. Les scènes du village, les activités du Père Noël et les restes de neige ne sont pas dessinés dans ce thème ; ils restent mémorisés pour retrouver le mode Noël tel qu'il était.

## Personnages et apparitions à créer

### Docteurs

Les dix-sept silhouettes sont en place : les Docteurs 1 à 15, le Docteur de la Guerre et le Docteur Fugitive. Elles se distinguent par leurs vêtements, coiffures et accessoires emblématiques, sans dépendre de détails de visage minuscules.

### Compagnons

- K9 : patrouille sur la barre des tâches, avec commande manuelle. Il rejoint parfois un Docteur et l'accompagne pendant son apparition.
- Le TARDIS : arrivée avec flash bleu, présence courte, puis départ dans le vortex. Il doit être l'apparition centrale du thème.

### Ennemis et clins d'œil

Daleks, Cybermen, Anges Pleureurs et Silence ont une première apparition commune, courte et aléatoire, avec une commande pour déclencher une rencontre. Autres apparitions possibles ensuite : Sontariens, Judoon, Ood, Vashta Nerada ou le Maître.

- Les Daleks glissent le long de la barre des tâches et les Cybermen avancent en marche régulière. Ajouter ensuite de courtes répliques.
- L'Ange Pleureur reste parfaitement immobile lorsqu'il est visible. Si une fenêtre ou un écran plein format le masque, il réapparaît à un autre endroit lorsqu'il est de nouveau visible.
- Le Silence disparaît lorsqu'une fenêtre le masque, puis réapparaît ailleurs au changement de fenêtre.

## Ordre de réalisation

1. Stabiliser le choix de thème et l'ambiance du vortex sans modifier le mode Noël — terminé.
2. Ajouter le TARDIS et K9 comme premières apparitions — terminé.
3. Ajouter les Docteurs et les premiers ennemis — terminé.
4. Donner aux Anges Pleureurs et au Silence leurs comportements distinctifs — première version terminée.
5. Ajouter des réglages propres au thème seulement si les premières illustrations montrent qu'ils sont utiles.

## Direction visuelle

Illustrations lisses et modernes, cohérentes avec les sprites existants ; pas de pixel art ni de personnages dessinés par primitives géométriques dans le code. Les images doivent avoir un fond transparent et une pose lisible en petit. Pour les compositions sur la barre des tâches, garder des groupes de scènes espacés avec des zones vides.
