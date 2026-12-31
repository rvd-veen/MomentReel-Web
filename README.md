<p align="center"><img src="web/icon.svg" width="96" alt="MomentReel"></p>

# MomentReel Web

**[Nederlands](#nederlands)** · **[English](#english)**

## Nederlands

MomentReel in de browser: zet video's, foto's en muziek samen op je eigen server en download het resultaat. Proefversie 0.1.0.

### Zo werkt het

De pagina werkt op een telefoon en op een computer.

1. **Video's en foto's**: tik op *+ Toevoegen*. De bestanden worden naar je server geüpload. Pas de volgorde aan met ↑ ↓ of sorteer ze.
2. **Instellingen**: kies waarvoor de video is, de kwaliteit, een titel, muziek en meer. Opties die geen effect hebben zijn grijs of verborgen.
3. **Maken**: tik op *Maak video*. Je mag de pagina sluiten; de server werkt door.
4. **Downloaden**: speel het resultaat af in de browser of download het.

### Starten

Gebruik `docker-compose.yml` als stack (GitHub Actions bouwt de image) en open `http://jouw-server:8080`.

- Geüploade bestanden en gemaakte video's blijven in de datamap tot je ze verwijdert.
- Geef je `/dev/dri` door aan de container, dan wordt eerst de videokaart (Intel Quick Sync) geprobeerd; lukt dat niet, dan doet de processor het werk. Het containerlog meldt welke van de twee.
- Bedoeld voor je thuisnetwerk. Zet het niet op internet zonder inlog en HTTPS.

### Niet in deze versie

Draaien, inkorten, proefje en duur per foto uit de Windows-app.

De conversiecode is een kopie van die van MomentReel, dus een verbetering daar moet ook hier worden gedaan. De image gebruikt de FFmpeg van Jellyfin (GPL).

## English

MomentReel in the browser: put videos, photos and music together on your own server, and download the result. Trial version 0.1.0.

### How it works

The page is in Dutch and works on a phone and on a computer.

1. **Video's en foto's**: tap *+ Toevoegen*. Files are uploaded to your server. Change the order with ↑ ↓ or sort them.
2. **Instellingen**: choose what the video is for, the quality, a title, music and more. Options that have no effect are greyed out or hidden.
3. **Maken**: tap *Maak video*. You may close the page; the server keeps working.
4. **Downloaden**: play the result in the browser or download it.

### Start

Use `docker-compose.yml` as a stack (the image is built by GitHub Actions) and open `http://your-server:8080`.

- Files you upload and videos that are made stay in the data folder until you remove them.
- With `/dev/dri` passed to the container the graphics card (Intel Quick Sync) is tried; when that fails the processor does the work. The container log says which.
- Meant for your home network. Do not put it on the internet without a login and HTTPS.

### Not in this version

Turning, trimming, sample and per-photo duration of the Windows app.

The conversion code is a copy of MomentReel's, so a fix there has to be made here too. The image uses the FFmpeg of Jellyfin (GPL).
