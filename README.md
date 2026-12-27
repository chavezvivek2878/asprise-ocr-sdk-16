<h1 align="center">Asprise OCR SDK 16 - Windows Document Capture Toolkit on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-0a65c2?style=flat" alt="Version 2026"></p>

<p align="center"><i>Asprise OCR SDK 16 - OCR SDK, Windows text extraction, searchable PDF, image to text, .NET OCR</i></p>

<p align="center"><img src="./assets/cover.png" alt="Asprise OCR SDK 16 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://chavezvivek2878.github.io/asprise-ocr-sdk-16/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A is a senior .NET developer at a small document services shop outside Leeds. She has wired Asprise OCR SDK 16 into scanning front ends for 14 months, mostly pulling invoice text and building searchable PDFs for a records team that hates retyping.

## Opening question
​
> Q: What does a normal day with Asprise OCR SDK 16 actually look like for you?
​
Most days it is a batch of scanned invoices dropped into a watched folder. The engine reads each page, returns text blocks with coordinates, and her job is deciding what to trust. `OcrEngine.Recognize` with the block layout option gives her per line rectangles she can map onto parser rules.

## On the workflow
​
> Q: How do you start a new project with Asprise OCR SDK 16?

She always begins with the `LoadImage` call on a handful of worst case scans, not the clean ones. Getting the skew and the DPI right up front beats rewriting the parsing logic later. She keeps a small console harness around just for that first look at raw output.

> Q: What happens in the middle of a working session?

That is when the text comes back messy. `Result.TextInRegion` is her workhorse, because she can crop to the table area on the page and ignore the header noise entirely. She also leans on the `TextLine` colour assignment to see which lines the engine flagged as low confidence before they reach production.

> Q: How do you finish and hand something over?

Two outputs, usually. A text file for the downstream parser and a searchable PDF for the human side. The `SavePdfWithText` path does the second one in the same pass, so the records team gets something they can search instead of a flat image. Then she logs the confidence scores per batch and moves on.

## Hot takes

| Topic | Hot take |
|---|---|
| DPI | 300 is the default and it is the right one |
| Deskew | worth enabling from day one |
| Auto rotation | overrated in practice, check manually |
| Regex parsing | worth learning early, more than the API |
| Confidence scores | ignore them until you regret it |

## Closing question

> Q: What would you tell someone starting with Asprise OCR SDK 16 today?

Turn on deskew before anything else. A lot of what looks like OCR failure is a scan at half a degree off, and `AutoDeskew` fixes it before the engine ever sees the page. She spent two weeks blaming the parser for something that setting corrected in a single line.

## Notes

Asprise and Asprise OCR SDK are trademarks of Asprise. This page is an independent write up and is not affiliated with the vendor. Behaviour of the SDK depends on your images, DPI and Windows build, so test on your own scans.

<!-- m:0c356aabf6 -->

