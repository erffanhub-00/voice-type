![VoiceType](assets/banner-jellykit.svg)

# voice-type

**English: [README.md](README.md)**

تایپ صوتی کوچک و آفلاین برای ویندوز. میانبر یا دکمه میکروفون رو بزن، حرف بزن و
کلمه‌هات همون‌جا که نشانگر هست نوشته می‌شن؛ توی تلگرام، مرورگر، Word،
ویرایشگرت، هرجا که تایپ می‌کنی. با کیبورد خودت اصلاحشون کن و ادامه بده.

بدون حساب کاربری، بدون ابر، بدون اشتراک. تشخیص گفتار روی کامپیوتر خودت با
[TinyASR](https://github.com/dkaraush/tinyasr)، موتور متن‌باز تلگرام، انجام می‌شه.

## چطور کار می‌کنه

یک نوار شناور کوچیک روی صفحه‌ست با دقیقاً سه دکمه:

- **تنظیمات** — زبان‌هایی رو که می‌خوای دانلود و فعال کن
- **زبان** — بین زبان‌های فعالت سوییچ کن
- **میکروفون** — شروع ضبط؛ دوباره بزن تا متوقف بشه

توقف هیچ‌وقت برنامه رو نمی‌بنده. یک کلمه رو با کیبوردت اصلاح کن، نشانگر رو
هرجا خواستی بذار و دوباره حرف بزن.

میانبر (پیش‌فرض `Ctrl + Alt + Space`) از هرجا ضبط رو شروع و متوقف می‌کنه،
دقیقاً مثل تایپ صوتی خود ویندوز؛ ولی با فارسی و بیش از ۷۰ زبان، و بعد از
دانلود یک‌باره زبان کاملاً آفلاین.

## زبان‌ها

تنظیمات رو باز کن و فقط زبان‌هایی رو دانلود کن که لازم داری، هر کدوم حدود
۳۰ مگابایت. هر زبانی رو هر وقت خواستی غیرفعال کن و هر وقت خواستی دوباره
فعالش کن. متن زنده موقع حرف‌زدن توی نوار دیده می‌شه و جمله‌های تمام‌شده با
نقطه‌گذاری سر نشانگر تایپ می‌شن.

## حریم خصوصی

- صدا هیچ‌وقت از کامپیوترت بیرون نمی‌ره
- بدون حساب، بدون تاریخچه، بدون ردیابی
- میکروفون فقط وقتی بازه که داری حرف می‌زنی و نوار و آیکن کنار ساعت واضح
  نشونش می‌دن
- تنها استفاده از اینترنت، دانلود زبانیه که خودت خواستی

## دانلود

نصب‌کننده رو از [Releases](https://github.com/erffanhub-00/voice-type/releases) بگیر.

ویندوز ممکنه بار اول برای برنامه بدون امضا هشدار بده: **More info → Run anyway**
رو بزن.

## ساخت از سورس

```powershell
python scripts/make-icons.py
cd src-tauri
cargo tauri build
```

به Rust و پیش‌نیازهای Tauri برای ویندوز نیاز داره.

## لایسنس

MIT — فایل [LICENSE](LICENSE) رو ببین. TinyASR و مدل‌هاش Apache-2.0 هستن،
از تلگرام / dkaraush.

---

## Me
[![Telegram](https://img.shields.io/badge/Telegram-erffan__hub-blue?style=for-the-badge&logo=telegram)](https://t.me/erffan_hub)
[![Twitter](https://img.shields.io/badge/Twitter-@Erffanhub__00-000000?style=for-the-badge&logo=x&logoColor=white)](https://x.com/Erffanhub_00)
[![Gist](https://img.shields.io/badge/Gist-Profile-000000?style=for-the-badge&logo=github)](https://gist.github.com/erffanhub-00)
[![Github](https://img.shields.io/badge/Github-Profile-000000?style=for-the-badge&logo=github)](https://github.com/erffanhub-00)
