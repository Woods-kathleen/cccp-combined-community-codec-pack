<h1 align="center">Cccp Combined Community Codec Pack - DirectShow playback bundle on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2b8a3e?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Cccp Combined Community Codec Pack - codec pack, DirectShow filters, media playback, Windows codecs</i></p>

<p align="center"><img src="./assets/cover.png" alt="Cccp Combined Community Codec Pack on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Install Guide for Windows 10/11</h2>
​
<p align="center">
  <a href="https://woods-kathleen.github.io/cccp-combined-community-codec-pack/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A subtitle timing editor who has worked with fansub groups for about eight years. CCCP has been on every Windows machine the user has owned since then, mostly for checking raw and encoded video before timing passes.

## Opening question

> Q: What does CCCP actually do in your day to day?
​
It is the thing that makes a file just play. I drop a raw MKV or an AVI from a translator into a player and it decodes without me hunting for a codec. Before CCCP that was a whole afternoon of downloading filters and hoping nothing conflicted.

## On the workflow

> Q: How do you start a session with it?

I check the file first with MediaInfo, then open it in the bundled player. If the audio stream is AC3 or FLAC and the video is H.264, I know CCCP's filters will handle it, so I can jump straight into timing instead of fixing playback.

> Q: What happens in the middle of a session?

I scrub a lot. When a line sounds off I jump back and forth in the player, and the DirectShow filter graph CCCP sets up keeps seeking responsive. The one thing I watch is the video renderer setting, because switching it mid project means reopening the file.

> Q: And when you finish and hand off?

I do not deliver media, I deliver timing files. But before sending anything I play the finished encode start to finish in the bundled player. If CCCP plays it cleanly, I know the group's encoder did not leave a broken stream.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Bundled player | fine at defaults, do not over tune it |
| Codec packs | worth it if you actually watch anime raws |
| Filter conflicts | the real reason packs still exist |
| 10 bit video | handle it early or suffer later |
| MediaInfo | install it alongside, non negotiable |

## Closing question

> Q: What would you tell someone starting with CCCP today?

Leave the default filter settings alone. People install a pack and immediately start unchecking things, then wonder why a file will not play. The defaults were chosen for a reason. The one habit worth adopting from day one is checking every file in MediaInfo before opening it.

## Notes

CCCP is a community maintained bundle of third party codecs and playback components. Individual filters remain the property of their respective authors, and behavior can differ between Windows builds and player versions.

<!-- m:2c073a5edb -->

