import {
  siAliexpress,
  siBluesky,
  siBoosty,
  siChessdotcom,
  siClaude,
  siCoursera,
  siDeepl,
  siDeepseek,
  siDiscord,
  siDota2,
  siDribbble,
  siBehance,
  siDuolingo,
  siEbay,
  siEpicgames,
  siFacebook,
  siFigma,
  siGithub,
  siGitlab,
  siGmail,
  siGoogle,
  siGooglecalendar,
  siGoogledocs,
  siGoogledrive,
  siGooglegemini,
  siGooglemaps,
  siGooglemeet,
  siGoogletranslate,
  siHabr,
  siHuggingface,
  siImdb,
  siInstagram,
  siKinopoisk,
  siLeetcode,
  siLichess,
  siMaildotru,
  siMedium,
  siMiro,
  siNetflix,
  siNotion,
  siNpm,
  siOdnoklassniki,
  siPerplexity,
  siPinterest,
  siReddit,
  siRoblox,
  siSoundcloud,
  siSpotify,
  siStackoverflow,
  siSteam,
  siSubstack,
  siTelegram,
  siThreads,
  siTiktok,
  siTrello,
  siTwitch,
  siVimeo,
  siVk,
  siWhatsapp,
  siWikipedia,
  siX,
  siYcombinator,
  siYoutube,
  siZoom,
  type SimpleIcon,
} from 'simple-icons';
import type { Item } from './model/types';

/**
 * Icons are bundled rather than downloaded: fetching favicons would tell a
 * server which sites the user visits.
 */
const SITES: Record<string, SimpleIcon> = {
  'aliexpress.com': siAliexpress,
  'aliexpress.ru': siAliexpress,
  'behance.net': siBehance,
  'boosty.to': siBoosty,
  'bsky.app': siBluesky,
  'calendar.google.com': siGooglecalendar,
  'chess.com': siChessdotcom,
  'claude.ai': siClaude,
  'coursera.org': siCoursera,
  'deepl.com': siDeepl,
  'deepseek.com': siDeepseek,
  'discord.com': siDiscord,
  'docs.google.com': siGoogledocs,
  'dribbble.com': siDribbble,
  'drive.google.com': siGoogledrive,
  'duolingo.com': siDuolingo,
  'e.mail.ru': siMaildotru,
  'ebay.com': siEbay,
  'epicgames.com': siEpicgames,
  'facebook.com': siFacebook,
  'figma.com': siFigma,
  'gemini.google.com': siGooglegemini,
  'github.com': siGithub,
  'gitlab.com': siGitlab,
  'google.com': siGoogle,
  'google.ru': siGoogle,
  'habr.com': siHabr,
  'huggingface.co': siHuggingface,
  'imdb.com': siImdb,
  'instagram.com': siInstagram,
  'kinopoisk.ru': siKinopoisk,
  'leetcode.com': siLeetcode,
  'lichess.org': siLichess,
  'mail.google.com': siGmail,
  'mail.ru': siMaildotru,
  'maps.google.com': siGooglemaps,
  'medium.com': siMedium,
  'meet.google.com': siGooglemeet,
  'miro.com': siMiro,
  'netflix.com': siNetflix,
  'notion.com': siNotion,
  'notion.so': siNotion,
  'npmjs.com': siNpm,
  'ok.ru': siOdnoklassniki,
  'perplexity.ai': siPerplexity,
  'pinterest.com': siPinterest,
  'pinterest.ru': siPinterest,
  'reddit.com': siReddit,
  'roblox.com': siRoblox,
  'soundcloud.com': siSoundcloud,
  'spotify.com': siSpotify,
  'stackoverflow.com': siStackoverflow,
  'steamcommunity.com': siSteam,
  'steampowered.com': siSteam,
  'substack.com': siSubstack,
  't.me': siTelegram,
  'telegram.org': siTelegram,
  'threads.com': siThreads,
  'threads.net': siThreads,
  'tiktok.com': siTiktok,
  'translate.google.com': siGoogletranslate,
  'trello.com': siTrello,
  'twitch.tv': siTwitch,
  'twitter.com': siX,
  'vimeo.com': siVimeo,
  'vk.com': siVk,
  'vk.ru': siVk,
  'whatsapp.com': siWhatsapp,
  'wikipedia.org': siWikipedia,
  'x.com': siX,
  'ycombinator.com': siYcombinator,
  'youtu.be': siYoutube,
  'youtube.com': siYoutube,
  'zoom.us': siZoom,
};

/** Only needed by demo data: real apps bring the icon of their executable. */
const APPS: Record<string, SimpleIcon> = {
  'discord.exe': siDiscord,
  'dota2.exe': siDota2,
  'figma.exe': siFigma,
  'spotify.exe': siSpotify,
  'steam.exe': siSteam,
  'telegram.exe': siTelegram,
};

const COLORS: Record<string, string> = {
  'amazon.com': '#ff9900',
  'avito.ru': '#00aaff',
  'chatgpt.com': '#10a37f',
  'code.exe': '#0078d4',
  'dzen.ru': '#2c2c2e',
  'explorer.exe': '#d99a1c',
  'homebudget.exe': '#30a46c',
  'linkedin.com': '#0a66c2',
  'msedge.exe': '#0c8f8f',
  'ozon.ru': '#005bff',
  'pikabu.ru': '#7aa83c',
  'rutube.ru': '#14191f',
  'wildberries.ru': '#a31aa3',
  'winword.exe': '#185abd',
  'ya.ru': '#fc3f1d',
  'yandex.ru': '#fc3f1d',
};

export interface Brand {
  /** SVG path on a 24x24 grid; without it the first letter is shown. */
  path?: string;
  background: string;
  foreground: string;
}

export function brandFor(item: Item): Brand {
  const name = item.key.split('|')[0]!;
  const icon = item.kind === 'site' ? SITES[name] : APPS[name];
  const background = icon
    ? `#${icon.hex}`
    : (COLORS[name] ?? `hsl(${hue(name)} 42% 42%)`);
  return {
    ...(icon && { path: icon.path }),
    background: background === '#000000' ? '#2c2c2e' : background,
    foreground: isLight(background) ? '#1c1c1e' : '#fff',
  };
}

function hue(text: string): number {
  let hash = 0;
  for (const char of text) hash = (hash * 31 + char.codePointAt(0)!) % 360;
  return hash;
}

function isLight(color: string): boolean {
  if (!color.startsWith('#')) return false;
  const n = parseInt(color.slice(1), 16);
  return (((n >> 16) & 255) * 299 + ((n >> 8) & 255) * 587 + (n & 255) * 114) / 1000 > 190;
}
