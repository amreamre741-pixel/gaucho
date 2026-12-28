# 🚀 دليل تشغيل سيرفر Twin City Legends على VPS (خطوة بخطوة)

## 1. مواصفات الـ VPS المطلوبة
أي سيرفر **Ubuntu 22.04 / 24.04** رخيص يكفي تماماً للبداية (2 vCPU · 2GB RAM · 20GB SSD):
- **Hetzner Cloud** (~4€/شهر) أو **Contabo** أو **Vultr** أو **DigitalOcean**.

## 2. التشغيل بأمر واحد فقط
ادخل على السيرفر عبر SSH (`ssh root@<IP_السيرفر>`) والصق هذا الأمر:

```bash
git clone https://github.com/amreamre741-pixel/gaucho.git && cd gaucho && chmod +x deploy_vps.sh && ./deploy_vps.sh
```

السكربت يقوم تلقائياً بـ:
1. تثبيت **Docker**.
2. اكتشاف الـ **IP العام** للسيرفر وربطه بـ `CQ2_GAME_HOST`.
3. فتح المنافذ المطلوبة في الجدار الناري (`8020` · `5816` · `9528`).
4. بناء السيرفر وتشغيله 24/7 مع حفظ حسابات وشخصيات اللاعبين داخل مجلد `data/` حتى لا تضيع عند التحديث.

## 3. فتح لوحة تحكم المطور (GM Dashboard)
من متصفح هاتفك افتح الرابط الذي سيظهر في نهاية التشغيل:
```
http://<IP_السيرفر>:9528/admin?key=youcefdz2026
```
*(يمكنك تغيير كلمة السر `TCL_ADMIN_KEY` أو سرعة التلفيل `TCL_EXP_RATE` في أي وقت من ملف `.env` ثم تشغيل `docker compose up -d`).*

## 4. أوامر مفيدة لإدارة السيرفر
- **مشاهدة سجل السيرفر مباشرة:** `docker compose logs -f`
- **إعادة تشغيل السيرفر:** `docker compose restart`
- **تحديث السيرفر من GitHub:** `git pull && docker compose up -d --build`
- **إيقاف السيرفر:** `docker compose down`
