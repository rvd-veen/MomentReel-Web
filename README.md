<div align="center">

<img src="web/icon.svg" width="96" alt="">

# MomentReel Web

**Je mooiste momenten op één rol, op je eigen server.** Video's, foto's en muziek in één filmpje, gewoon in de browser.<br>
**Your favourite moments on one reel, on your own server.** Videos, photos and music in one movie, right in the browser.

**[🇳🇱 Nederlands](#nederlands)** · **[🇬🇧 English](#english)**

<sub>De Windows-app / The Windows app: [MomentReel](https://github.com/rvd-veen/MomentReel)</sub>

</div>

---

## Nederlands

Maak van losse video's en foto's één filmpje, met muziek, een titel en vloeiende overgangen, **in je browser en op je eigen server**. Kies waarvoor: een **memory ball**, **tv**, **telefoon** of **social media**. Proefversie 0.1.0.

### ✨ Nieuw

- **Eerlijk over scherpte:** kies je een groter formaat dan je bestanden zelf zijn, dan zegt de pagina dat het niet scherper wordt.
- **Tekstgrootte kiezen:** klein, normaal of groot.
- **Vloeiende overgangen, zoals een regisseur.** Na meer dan zes uur gaat het eerst even naar zwart. Kies anders *Via zwart* of *Geen*.
- **Geluid in balans.** Alle video's klinken ongeveer even hard, en de muziek gaat zachter bij stemmen of andere geluiden. Allebei uit te zetten.
- **Stijl kiezen** voor de hele video: Origineel, Levendig, Warm, Koel, Zwart-wit of Nostalgie.
- **Eigen foto achter de titel**, naast zwart en het eerste beeld.
- **Maak het levendig:** foto's die langzaam bewegen.

### 🎬 In vier stappen

1. **Video's en foto's**: tik op *+ Toevoegen*. De bestanden worden naar je server geüpload. Pas de volgorde aan met ↑ ↓ of sorteer ze.
2. **Waar is je video voor?**: tik op *Memory ball*, *Tv*, *Mobiel*, *Anders* of *Socials*. Bij *Socials* kies je het platform (YouTube en Shorts, TikTok, Instagram, Facebook, LinkedIn, X of WhatsApp-status). De passende instellingen worden vooraf ingevuld; pas aan wat je wilt.
3. **Maken**: bekijk eventueel een *Korte demo*. Tik dan op *Maak video…*, controleer het overzicht en geef akkoord. Je mag de pagina sluiten; de server werkt door.
4. **Downloaden**: speel het resultaat af in de browser of download het.

Met *Nieuwe video* begin je opnieuw: de lijst, titel, muziek en instellingen worden gewist. Gemaakte video's en je originelen blijven staan.

De pagina werkt op een telefoon en op een computer, in het Nederlands of Engels. Kies rechtsboven **NL** of **EN**. De eerste keer volgt de pagina de taal van je browser; je keuze wordt op dat apparaat onthouden.

### 📸 Zo ziet het eruit

<table>
<tr><td width="50%" valign="top"><img src="docs/1-bestanden.png" width="100%" alt="1. Bestanden toevoegen"><br><sub>1. Bestanden toevoegen</sub></td><td width="50%" valign="top"><img src="docs/2-instellingen.png" width="100%" alt="2. Instellingen"><br><sub>2. Instellingen</sub></td></tr>
<tr><td width="50%" valign="top"><img src="docs/3-maken.png" width="100%" alt="3. Video maken"><br><sub>3. Video maken</sub></td><td width="50%" valign="top"><img src="docs/4-downloaden.png" width="100%" alt="4. Downloaden"><br><sub>4. Downloaden</sub></td></tr>
</table>

<p align="center"><img src="docs/donker.png" width="300" alt="Donkere weergave"><br><sub>Op een toestel in donkere modus is de pagina donker.</sub></p>

De stijl: ronde kaarten, een glazen balk bovenin en onderin, en grote knoppen die op een telefoon goed te raken zijn.

### 🧠 Slimme volgorde

Je hoeft niets te sorteren. MomentReel kijkt eerst naar de opnamedatum van de camera, dan naar datum en tijd in de bestandsnaam, dan naar het cameranummer (`DSC_0041` hoort vlak voor `DSC_0042`) en als laatste naar de datum van het bestand. Een **?** betekent dat de plek geschat is, een **!** dat jij het bestand buiten de datumvolgorde hebt gezet. **Zet op datum** zet alles terug.

### 🎵 Muziek

Er zitten 10 muziekjes bij, door de app zelf gemaakt en vrij te gebruiken in je video's. Eigen muziek kan ook. De muziek begint en eindigt zacht en herhaalt als hij korter is dan de video (alles aan te passen). Een balk toont welk bestand op welk stuk van de muziek valt.

### ✨ Wat kun je ermee?

| | |
|---|---|
| 🎞️ **Samenvoegen** | Video's en foto's door elkaar tot één filmpje, vanzelf op volgorde van opname. |
| ✂️ **Even bijwerken** | Draaien, spiegelen, begin en eind kiezen, rechtzetten, helderheid, snelheid en geluid. |
| 🌙 **Sfeer** | Overgangen, stijlen, een titel en muziek. |
| 📁 **Van je server** | Kies bestanden uit mappen op je NAS, zonder te kopiëren. |
| 📱 **Elk toestel** | Telefoon of computer, licht of donker, Nederlands of Engels. |

**Je originelen worden nooit gewijzigd.**

#### Een bestand aanpassen

Met ✎ naast een bestand kun je draaien, spiegelen en het begin en eind kiezen. Onder **Meer aanpassen** staan kantelen (rechtzetten), helderheid, snelheid en geluid. Je eigen bestand blijft zoals het was. Het voorbeeld werkt voor bestanden die je browser kan afspelen.

### 📦 Installeren

Plak deze stack in Portainer (*Stacks → Add stack*), of bewaar hem als `docker-compose.yml` en draai `docker compose up -d`. Open daarna `http://jouw-server:8080`. Je hoeft zelf niets te bouwen: GitHub Actions maakt de image.

```yaml
services:
  momentreel:
    # Built by GitHub Actions; use "build: ." instead to build it yourself.
    image: ghcr.io/rvd-veen/momentreel-web:latest
    pull_policy: always
    container_name: momentreel
    init: true
    restart: unless-stopped
    ports:
      - "8080:8080"
    volumes:
      - ./data:/data
      # Optional: folders to pick videos, photos and music from, read only.
      # - /path/to/your/media:/media:ro
    # Intel graphics card; remove these two lines when there is none.
    devices:
      - /dev/dri:/dev/dri
    environment:
      - TZ=UTC
      # Optional; the user name is momentreel.
      # - MOMENTREEL_PASSWORD=
```

- `8080:8080`: is poort 8080 al bezet, verander dan alleen het eerste getal.
- `./data:/data`: hier staan je bestanden. Zet links gerust een eigen map.
- `/dev/dri`: heeft je server geen videokaart, haal de twee regels `devices` dan weg.
- Wil je een wachtwoord, haal dan het `#` weg bij `MOMENTREEL_PASSWORD` en vul er een in.

- Geüploade bestanden en gemaakte video's blijven in de datamap tot je ze verwijdert.
- Geef je `/dev/dri` door aan de container, dan wordt eerst de videokaart (Intel Quick Sync) geprobeerd; lukt dat niet, dan doet de processor het werk. Het containerlog meldt welke van de twee.
- Bedoeld voor je thuisnetwerk. Zet het niet op internet zonder inlog en HTTPS.

### 📁 Bestanden van je NAS of server

Naast uploaden kun je video's, foto's en muziek kiezen uit een map op de server. Er wordt niets gekopieerd en je originelen blijven ongewijzigd.

Voeg in de stack onder `volumes` je map toe, met `:ro` (alleen lezen) erachter:

```yaml
      - /pad/naar/videos:/media/videos:ro
      - /pad/naar/muziek:/media/muziek:ro
```

Elke map onder `/media` verschijnt in de kiezer. Ook grote mappen blijven handig: toon alles, alleen video's of alleen foto's, zoek op naam (ook in submappen), sorteer op naam of datum, bekijk voorbeeldplaatjes en kies alles wat gevonden is in één keer. Je keuze blijft staan als je naar een andere map gaat. Zonder gekoppelde map zijn de knoppen *Kiezen van de server* en *Muziek van de server* niet zichtbaar. Iedereen die de pagina kan openen, kan uit deze mappen kiezen: stel dus een wachtwoord in als dat niet mag.

<p align="center"><img src="docs/server.png" width="300" alt="Kiezen van de server"></p>

<details>
<summary><b>🔧 Alle details: instellingen, verwerking en verschillen met Windows</b></summary>

#### Wat je kunt instellen

| Instelling | Wat het doet |
|---|---|
| Waar is je video voor? | Memory ball, Tv, Mobiel, Anders of Socials, elk met eigen beginwaarden. Socials kent ook staand 4:5 en 1440 × 2560. Formaten: memory ball 480×480, vierkant 720 of 1080, tv 720p, 1080p, 2K (2560×1440) of 4K (3840×2160), telefoon staand. De pagina zegt welk formaat bij je bestanden past |
| Belasting server | Hoeveel de server mag werken: vol, half of rustig (helft of kwart van de processorkernen) |
| Kwaliteit | Normaal, Hoog of Beste; hoger geeft een groter bestand |
| Samenvoegen tot één video | Aan: alles achter elkaar. Uit: een aparte video per bestand |
| Beeld | *Alles zien* (balken) of *Vullen* (randen wegsnijden) |
| Overgang | *Vloeiend* (standaard; na meer dan zes uur eerst even naar zwart), *Via zwart* of *Geen* |
| Seconden per foto | Hoe lang elke foto in beeld blijft |
| Titel | Een titel van 3 seconden aan het begin, op zwart, het eerste beeld of een eigen foto |
| Muziek | Eigen muziek eronder, met apart volume voor muziek en video's |
| Videokaart | Sneller maken; lukt het niet, dan doet de processor het |
| Geluid overal even hard | Alle video's ongeveer even luid |
| Muziek zachter bij praten | De muziek maakt ruimte voor geluid uit de video |
| Stijl | Zes kleurstijlen voor de hele video |

#### Zo gaat je bestand door de app

```mermaid
flowchart LR
    A[Telefoon of pc] -->|uploaden| B[Jouw server]
    B --> C{Videokaart lukt?}
    C -->|ja| D[Maken met videokaart]
    C -->|nee| E[Maken met processor]
    D --> F[Afspelen of downloaden]
    E --> F
```

#### Niet in deze versie

Dit kan wel in de Windows-app, maar hier niet: duur per foto, pauzeren of stoppen en bewaren, de schatting van lengte en grootte, en de indeling die met een breed scherm meeschaalt.

De conversiecode is een kopie van die van MomentReel, dus een verbetering daar moet ook hier worden gedaan. De image gebruikt de FFmpeg van Jellyfin (GPL).

</details>

---

## English

Turn loose videos and photos into one movie, with music, a title and smooth transitions, **in your browser and on your own server**. Pick what it is for: a **memory ball**, **TV**, **phone** or **social media**. Trial version 0.1.0.

### ✨ New

- **Honest about sharpness:** pick a size larger than your files and the page tells you it will not get sharper.
- **Text size:** small, normal or large.
- **Smooth transitions, like a director.** More than six hours apart, it goes to black first. Or choose *Through black* or *None*.
- **Balanced sound.** All videos sound about equally loud, and the music goes down when voices or other sounds are heard. Both can be turned off.
- **Pick a style** for the whole video: Original, Vivid, Warm, Cool, Mono or Nostalgia.
- **Your own photo behind the title**, besides black and the first picture.
- **Make it lively:** slowly moving photos.

### 🎬 Four steps

1. **Videos and photos**: tap *+ Add*. Files are uploaded to your server. Change the order with ↑ ↓ or sort them.
2. **What is your video for?**: tap *Memory ball*, *TV*, *Mobile*, *Other* or *Socials*. With *Socials* you pick the platform (YouTube and Shorts, TikTok, Instagram, Facebook, LinkedIn, X or WhatsApp status). Suitable settings are filled in; change what you like.
3. **Make**: watch a *Short demo* if you want. Then tap *Make video…*, check the summary and confirm. You may close the page; the server keeps working.
4. **Download**: play the result in the browser or download it.

*New video* starts over: the list, title, music and settings are cleared. Made videos and your originals stay.

The page works on a phone and on a computer, in English or Dutch. Choose **EN** or **NL** at the top right. The first time it follows the language of your browser; your choice is remembered on that device.

### 📸 What it looks like

<table>
<tr><td width="50%" valign="top"><img src="docs/en-1-bestanden.png" width="100%" alt="1. Add files"><br><sub>1. Add files</sub></td><td width="50%" valign="top"><img src="docs/en-2-instellingen.png" width="100%" alt="2. Settings"><br><sub>2. Settings</sub></td></tr>
<tr><td width="50%" valign="top"><img src="docs/en-3-maken.png" width="100%" alt="3. Make the video"><br><sub>3. Make the video</sub></td><td width="50%" valign="top"><img src="docs/en-4-downloaden.png" width="100%" alt="4. Download"><br><sub>4. Download</sub></td></tr>
</table>

<p align="center"><img src="docs/en-donker.png" width="300" alt="Dark mode"><br><sub>On a device in dark mode the page is dark.</sub></p>

The look: rounded cards, a glass bar at the top and bottom, and large buttons that are easy to hit on a phone.

### 🧠 Smart order

Nothing to sort by hand. MomentReel looks at the camera's recording date first, then date and time in the file name, then the camera number (`DSC_0041` goes right before `DSC_0042`) and last the date of the file. A **?** means the place is an estimate, a **!** that you moved the file out of date order. **Put in date order** puts everything back.

### 🎵 Music

Ten pieces come with the app, synthesised by the app itself and free to use in your videos. Your own music works too. Music fades in and out and repeats when it is shorter than the video (all adjustable). A bar shows which file falls on which part of the music.

### ✨ What can it do?

| | |
|---|---|
| 🎞️ **Combine** | Videos and photos in any mix as one movie, sorted by when they were taken. |
| ✂️ **Quick fixes** | Turn, mirror, choose start and end, straighten, brightness, speed and sound. |
| 🌙 **Atmosphere** | Transitions, styles, a title and music. |
| 📁 **From your server** | Pick files from folders on your NAS, without copying. |
| 📱 **Any device** | Phone or computer, light or dark, Dutch or English. |

**Your originals are never changed.**

#### Changing a file

Use ✎ next to a file to turn or mirror it and choose start and end. **More changes** has tilt (straighten), brightness, speed and sound. Your own file stays as it was. The preview works for files your browser can play.

### 📦 Install

Paste this stack into Portainer (*Stacks → Add stack*), or save it as `docker-compose.yml` and run `docker compose up -d`. Then open `http://your-server:8080`. There is nothing to build yourself: GitHub Actions makes the image.

```yaml
services:
  momentreel:
    # Built by GitHub Actions; use "build: ." instead to build it yourself.
    image: ghcr.io/rvd-veen/momentreel-web:latest
    pull_policy: always
    container_name: momentreel
    init: true
    restart: unless-stopped
    ports:
      - "8080:8080"
    volumes:
      - ./data:/data
      # Optional: folders to pick videos, photos and music from, read only.
      # - /path/to/your/media:/media:ro
    # Intel graphics card; remove these two lines when there is none.
    devices:
      - /dev/dri:/dev/dri
    environment:
      - TZ=UTC
      # Optional; the user name is momentreel.
      # - MOMENTREEL_PASSWORD=
```

- `8080:8080`: if port 8080 is taken, change only the first number.
- `./data:/data`: your files live here. Use any folder on the left side.
- `/dev/dri`: if your server has no graphics card, remove the two `devices` lines.
- For a password, remove the `#` before `MOMENTREEL_PASSWORD` and fill one in.

- Files you upload and videos that are made stay in the data folder until you remove them.
- With `/dev/dri` passed to the container the graphics card (Intel Quick Sync) is tried; when that fails the processor does the work. The container log says which.
- Meant for your home network. Do not put it on the internet without a login and HTTPS.

### 📁 Files from your NAS or server

Besides uploading you can pick videos, photos and music from a folder on the server. Nothing is copied and your originals stay unchanged.

Add your folder under `volumes` in the stack, followed by `:ro` (read only):

```yaml
      - /path/to/videos:/media/videos:ro
      - /path/to/music:/media/music:ro
```

Every folder under `/media` shows up in the picker. Large folders stay easy: show everything, only videos or only photos, search by name (also in subfolders), sort by name or date, see previews and select everything that was found at once. Your selection stays when you move to another folder. Without a mounted folder the buttons *Choose from the server* and *Music from the server* are hidden. Anyone who can open the page can pick from these folders, so set a password if that is not wanted.

<p align="center"><img src="docs/en-server.png" width="300" alt="Choose from the server"></p>

<details>
<summary><b>🔧 All the details: settings, processing and differences from Windows</b></summary>

#### Settings

| Setting | What it does |
|---|---|
| What is your video for? | Memory ball, TV, mobile, other or socials, each with its own starting values. Socials also offers portrait 4:5 and 1440 × 2560. Sizes: memory ball 480×480, square 720 or 1080, TV 720p, 1080p, 2K (2560×1440) or 4K (3840×2160), portrait phone. The page says which size suits your files |
| Server load | How much the server may work: full, half or calm (half or a quarter of the processor cores) |
| Quality | Normal, high or best; higher makes a larger file |
| Join into one video | On: one video. Off: a separate video per file |
| Picture | *Show all* (bars) or *Fill* (crop the edges) |
| Transition | *Smooth* (default; more than six hours apart it goes to black first), *Through black* or *None* |
| Seconds per photo | How long each photo is shown |
| Title | A 3 second title at the start, on black, the first picture or your own photo |
| Music | Your own music, with separate volumes for music and videos |
| Graphics card | Faster; when it fails the processor does the work |
| Same loudness everywhere | All videos about equally loud |
| Lower music when people talk | The music makes room for sound in the video |
| Style | Six colour styles for the whole video |

#### What happens to your file

```mermaid
flowchart LR
    A[Phone or PC] -->|upload| B[Your server]
    B --> C{Graphics card works?}
    C -->|yes| D[Made with graphics card]
    C -->|no| E[Made with processor]
    D --> F[Play or download]
    E --> F
```

#### Not in this version

The Windows app has these, this version does not: duration per photo, pause or stop and keep, the estimate of length and size, and the layout that adapts to a wide screen.

The conversion code is a copy of MomentReel's, so a fix there has to be made here too. The image uses the FFmpeg of Jellyfin (GPL).

</details>
