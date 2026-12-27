<div align="center">

![SoundX Router Banner](../../static/logo1.png)

**L'outil studio de routage et de mixage audio multi-applications pour streamers, joueurs et créateurs.**

[![Version](https://img.shields.io/badge/Version-V1.0.5-blueviolet)](https://github.com/eYushaa/SoundXRouter/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-stable-orange.svg)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows-0078D6.svg)](https://www.microsoft.com/windows)
[![License](https://img.shields.io/badge/License-MIT-green.svg)](https://github.com/eYushaa/SoundXRouter)

**Langues :**
[English](../../README.md) ·
[Türkçe](README.tr.md) ·
[العربية](README.ar.md) ·
[Русский](README.ru.md) ·
[简体中文](README.zh.md) ·
[日本語](README.ja.md) ·
[עברית](README.he.md) ·
**Français** ·
[Deutsch](README.de.md) ·
[Español](README.es.md)

</div>

---

## Nouveautés de la V1.0.5 (Changelog)

- **Réécrit en Rust :** SoundX Router est désormais un seul exécutable natif d'environ 4 Mo au lieu de 135 Mo, sans Python ni serveur web local.
- **Moteur audio WASAPI natif :** Un pilote unique à faible latence remplace le choix MME / DirectSound / WDM-KS, Windows convertit automatiquement les fréquences et les périphériques sont mémorisés par leur identifiant Windows.
- **Vos réglages sont conservés :** `config.json`, `presets.json`, `keybinds.json` et le dossier `sounds/` restent compatibles ; les anciens choix de pilote et de périphériques sont convertis au premier lancement.

---

## Nouveautés de la V1.0.4 (Changelog)

- **Guide animé au premier lancement :** Un tutoriel interactif en 6 étapes s'ouvre automatiquement dans votre langue Windows (10 langues disponibles) et peut être relancé à tout moment via le bouton **`?`** en haut à gauche. Il détaille l'entrée micro, la sortie virtuelle, l'écoute casque sans écho, le mixeur d'applications et le Soundboard.
- **Configuration interactive et essai instantané dans le guide :** Sélectionnez votre pilote audio, votre micro principal, votre sortie virtuelle Master et le monitoring casque (interrupteur, périphérique et volume) directement depuis le guide, avec alerte anti-larsen en direct, bouton **Envoyer un son test** et essai **Tester le routage**.
- **Rappel dynamique du micro cible à la dernière étape :** Affiche automatiquement le nom exact du microphone de sortie configuré (avec copie en un clic) et explique comment le choisir comme entrée audio dans l'Enregistreur vocal, Discord, OBS ou vos autres applications.
- **Installateur VB-Cable intégré et détection en direct :** Télécharge et lance automatiquement l'installateur officiel VB-Audio Virtual Cable s'il est absent, puis détecte sa fin d'installation sans redémarrer SoundX Router.
- **Application à chaud des réglages et correctifs de rendu :** Modifier le pilote, les périphériques d'entrée/sortie, le casque de monitoring, l'ambiance sonore ou un préréglage pendant que le routage est actif s'applique désormais immédiatement sans interruption manuelle ; corrige également le centrage modal, l'oscilloscope pleine largeur et les espacements sous QtWebEngine Chromium 83.

---

## Nouveautés de la V1.0.3 (Changelog)

- **8 Thèmes Studio :** Sélecteur de thème intégré incluant **Verre Liquide (Liquid Glass)**, **Indigo Minuit**, **Blanc Lumière du Jour**, **Noir Pur AMOLED**, **Cyberpunk Néon**, **Forêt Émeraude**, **Coucher de Soleil** et **Nordique**, avec contrastes optimisés et palettes d'oscilloscope assorties.
- **10 Langues & Détection Automatique :** Interface complète en **English, Türkçe, العربية, Русский, 简体中文, 日本語, עברית, Français, Deutsch et Español**. Au premier lancement, la langue de Windows est détectée automatiquement (anglais par défaut si non prise en charge) et reste modifiable à tout moment depuis l'en-tête.
- **Refonte complète en icônes SVG vectorielles :** Remplacement de tous les émojis par des icônes SVG nettes et adaptées aux thèmes dans les onglets, cartes d'applications, contrôles muet, alertes et boutons du Soundboard.
- **Typographie par écriture & support RTL complet :** Polices dédiées (`Plus Jakarta Sans`, `Inter`, `Cairo`, `Rubik`, `Noto Sans SC`, `Noto Sans JP`), taille de police agrandie hors japonais pour une meilleure lisibilité, mise en page complète de droite à gauche (`RTL`) pour l'arabe et l'hébreu, et correction BiDi des parenthèses dans les menus déroulants de périphériques.
- **En-tête parfaitement centré & corrections visuelles :** Grille d'en-tête symétrique à 3 colonnes (`1fr auto 1fr`) maintenant les onglets strictement centrés (`0px` de décalage) lorsque le routage devient actif, suppression des bordures noires aux coins arrondis, bouton d'action raccourci en **DÉMARRER / ARRÊTER**, et polyfill `flex-gap` pour QtWebEngine Chromium 83.

---

## Captures d'écran

> Captures d'écran réalisées sur la version anglaise V1.0.3.

| Mixeur audio d'applications | Routage & Périphériques |
| :---: | :---: |
| ![Application Audio Mixer](../screenshots/app-mixer.png) | ![Routing and Devices](../screenshots/routing-devices.png) |

| Soundboard intégré | Thèmes Blanc Lumière du Jour & Noir Pur AMOLED |
| :---: | :---: |
| ![Soundboard](../screenshots/soundboard.png) | ![Daylight White Theme](../screenshots/theme-light.png) |

<div align="center">

![Pure Black AMOLED Theme](../screenshots/theme-amoled.png)

</div>

---

## Qu'est-ce que SoundX Router ?

**SoundX Router** est votre laboratoire sonore sur mesure sous Windows. Fini le micro brut et sans vie : fusionnez votre voix en temps réel avec vos morceaux, vos jeux, votre navigateur, des ambiances immersives et vos effets de soundboard dans un mélange unique, puis routez cette alchimie audio sur-mesure directement vers Discord, OBS Studio, vos jeux ou l'Enregistreur vocal.

### Fonctionnalités principales

1. **Mixeur audio multi-applications en temps réel :** Capturez et mixez l'audio de plusieurs applications vers votre flux micro avec curseurs indépendants (`0–150%`), bouton muet et vumètres par application.
2. **Pont micro virtuel :** Envoyez votre mix vers **SteelSeries Sonar - Microphone**, **VB-Audio Virtual Cable** ou tout autre pilote virtuel.
3. **Copie en 1 clic & Son test :** Copiez le nom du périphérique cible et envoyez un signal test pour vérifier immédiatement le niveau dans Discord ou OBS.
4. **Protection anti-boucle (Feedback) :** Détecte si le même périphérique virtuel est sélectionné en entrée et en sortie pour éviter tout larsen.
5. **Écoute casque intelligente (Smart Preview) :** Écoutez le mix final dans votre vrai casque sans le renvoyer dans votre microphone.
6. **Vumètres & Oscilloscope en direct :** Niveaux en temps réel pour **Entrée Micro**, **Mix Apps** et **Sortie Master**.
7. **Préréglages & Sauvegarde automatique :** Enregistrez vos profils dans `presets.json`; vos applications, niveaux, thème et langue sont sauvegardés dans `config.json`.
8. **Soundboard intégré :** Déclenchez des boucles d'ambiance depuis `sounds/` via des raccourcis clavier globaux (`keybinds.json`), même en jeu plein écran.

---

## Installation

Vous pouvez installer SoundX Router facilement en téléchargeant et en exécutant simplement `SoundXRouter-Setup.exe` depuis la page [Releases](https://github.com/eYushaa/SoundXRouter/releases).

---

## Configuration recommandée Discord / OBS

| Paramètre SoundX Router | Sélection dans SoundX Router | Entrée micro dans Discord / OBS |
| --- | --- | --- |
| **Microphone / Entrée principale** | Micro USB ou `CABLE Output (VB-Audio Virtual Cable)` | — |
| **Sortie virtuelle Master** | `SteelSeries Sonar - Microphone` ou `CABLE Input` | Choisissez le périphérique micro correspondant (`CABLE Output` ou `SteelSeries Sonar`) |
| **Écoute casque** | Votre casque ou haut-parleurs réels | Sélectionnez votre casque réel en sortie |

---

## Structure du projet

```text
SoundXRouter/
├── src/main.rs             # Fenêtre WebView2 sans bordure
├── src/api.rs              # API locale de l'interface
├── src/manager.rs          # Détection des périphériques, routage & gestion des préréglages
├── src/engine.rs           # Moteur audio faible latence WASAPI
├── src/app_mixer.rs        # Capture WASAPI par processus
├── src/devices.rs          # Utilitaires registre Windows & points de terminaison audio
├── src/hotkeys.rs          # Gestionnaire global de raccourcis clavier du Soundboard
├── Cargo.toml              # Dépendances Rust (cargo build --release)
├── templates/index.html    # Modèle HTML principal de l'interface studio
├── static/                 # Modules CSS, thèmes, i18n, polyfill flex-gap, JS & logo.ico
└── docs/                   # READMEs localisés et captures d'écran
```

---

<div align="center">

**Conçu avec soin par eYushaa**  
*Contrôlez votre son, maîtrisez votre stream.*

</div>
