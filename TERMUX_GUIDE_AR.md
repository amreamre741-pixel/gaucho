# 📱 دليل تشغيل سيرفر Twin City Legends على هاتف أندرويد (Termux + Playit.gg)

## الخطوة 1: تثبيت Termux (من F-Droid وليس Google Play!)
1. افتح الرابط من متصفح Chrome على هاتفك: https://f-droid.org/packages/com.termux/
2. انزل للأسفل واضغط **Download APK** وثبّت تطبيق **Termux**.

## الخطوة 2: تشغيل السيرفر بأمر واحد
افتح تطبيق **Termux** والصق هذا الأمر واضغط Enter:

```bash
pkg update -y && pkg install -y git rust clang && git clone https://github.com/amreamre741-pixel/gaucho.git && cd gaucho && chmod +x run_termux.sh && ./run_termux.sh
```

*(في أول مرة سيأخذ التثبيت والبناء حوالي 3–5 دقائق، وبعدها يشتغل في ثوانٍ!)*

## الخطوة 3: فتح لوحة المطور من هاتفك مباشرة
بينما Termux شغّال، افتح متصفح **Chrome** على هاتفك واذهب إلى:
```
http://127.0.0.1:9528/admin?key=youcefdz2026
```
ستفتح لك **لوحة تحكم Twin City Legends (youcefdz)** فوراً! 👑

## الخطوة 4: فتح السيرفر لأصدقائك عبر الإنترنت مجاناً (Playit.gg)
1. أنشئ حساباً مجانياً (بدون بطاقة) على https://playit.gg
2. افتح نافذة جديدة في Termux (اسحب من يسار الشاشة ← **New Session**) وشغّل عميل `playit` للـ Linux ARM64 (أو اربطه من لوحة playit.gg).
3. أنشئ **3 أنفاق TCP (Tunnels)** تشير إلى منافذ هاتفك:
   - `127.0.0.1:8020` (Auth)
   - `127.0.0.1:5816` (Game)
   - `127.0.0.1:9528` (Login / Admin)

## 🔄 كيف تحدّث السيرفر لاحقاً (بدون إعادة تنزيل اللعبة!)
في أي وقت نضيف فيه ميزات جديدة للسيرفر، افتح Termux واكتب:
```bash
cd ~/gaucho && git pull && ./run_termux.sh
```
