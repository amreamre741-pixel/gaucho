/*=====================
 * with love from bolzov (づ◕‿◕)づ
 * https://github.com/ibolzov
 * gaucho - conquer mobile private server
 =====================*/

use super::*;

const HELP: &str = "/level N | /tp map x y | /money N | /cps N | /item type [n] | /announce msg | /kick name | /ban acc | /unban acc | /heal | /ride | /rates | /who";

impl World {
    pub(super) fn broadcast_system(&self, msg: &str) {
        let pkt = frame(0x27c3, &talk(2005, msg));
        for p in self.players.values().filter(|p| p.ready) {
            let _ = p.tx.send(pkt.clone());
        }
    }

    pub(super) fn kick_player(&mut self, target_name: &str) -> String {
        let want = target_name.trim().to_lowercase();
        if want.is_empty() {
            return "Usage: /kick <player_name>".into();
        }
        let target_cid = self.players.iter()
            .find(|(_, p)| p.h.id != 0 && (p.h.name.to_lowercase() == want || p.h.account.to_lowercase() == want))
            .map(|(&cid, _)| cid);
        match target_cid {
            Some(tc) => {
                let pname = self.players[&tc].h.name.clone();
                self.send(tc, 0x27c3, &talk(2005, "[GM] You have been kicked from the server."));
                self.leave(tc);
                format!("Kicked {pname}")
            }
            None => format!("Player '{target_name}' is not online"),
        }
    }

    pub(super) fn ban_account(&mut self, target: &str, banned: bool) -> String {
        let key = target.trim().to_lowercase();
        if key.is_empty() {
            return "Usage: /ban <account>".into();
        }
        if crate::config::is_gm(&key, Some(&key)) {
            return "Cannot ban main GM account!".into();
        }
        if !self.accounts.set_banned(&key, banned) {
            return format!("Account '{key}' not found in accounts.json");
        }
        if banned {
            let _ = self.kick_player(&key);
            format!("Banned account '{key}'")
        } else {
            format!("Unbanned account '{key}'")
        }
    }

    pub(super) fn give_cps_to_player(&mut self, target_name: &str, amount: u32) -> String {
        let want = target_name.trim().to_lowercase();
        let target_cid = self.players.iter()
            .find(|(_, p)| p.h.id != 0 && (p.h.name.to_lowercase() == want || p.h.account.to_lowercase() == want))
            .map(|(&cid, _)| cid);
        match target_cid {
            Some(tc) => {
                let p = self.players.get_mut(&tc).unwrap();
                p.h.emoney = p.h.emoney.saturating_add(amount);
                let (id, em, pname) = (p.h.id, p.h.emoney, p.h.name.clone());
                self.send(tc, 0x27c0, &attrib(id, &[(29, em as u64)]));
                self.send(tc, 0x27c3, &talk(2005, &format!("[GM] You received +{amount} CPs! (Total: {em})")));
                format!("Gave +{amount} CPs to {pname} (Total: {em})")
            }
            None => format!("Player '{target_name}' is not online"),
        }
    }

    pub(super) fn admin_dashboard_html(&self, key: &str, notice: &str) -> String {
        let srv = crate::config::server_name();
        let exp = crate::config::exp_rate();
        let gold = crate::config::gold_rate();
        let total_acc = self.accounts.count();
        let mut online_list: Vec<&Player> = self.players.values().filter(|p| p.h.id != 0).collect();
        online_list.sort_by_key(|p| std::cmp::Reverse(p.h.level));
        let online_count = online_list.len();

        let mut rows = String::new();
        if online_list.is_empty() {
            rows.push_str("<tr><td colspan='6' style='text-align:center;color:#94a3b8;padding:18px'>لا يوجد لاعبون متصلون حالياً</td></tr>");
        } else {
            for p in online_list {
                rows.push_str(&format!(
                    "<tr><td><b>{}</b><br><small style='color:#94a3b8'>{}</small></td><td>مستوى {}</td><td>{} ({},{})</td><td>{}</td><td>{}</td><td>\
                    <a class='btn g' href='/admin/cps?key={key}&target={}&n=1000'>+1000 CPs</a> \
                    <a class='btn r' href='/admin/kick?key={key}&target={}'>طرد</a></td></tr>",
                    p.h.name, p.h.account, p.h.level, p.h.map, p.h.x, p.h.y, p.h.money, p.h.emoney,
                    p.h.name, p.h.name
                ));
            }
        }
        let notice_html = if notice.is_empty() {
            String::new()
        } else {
            format!("<div class='notice'>✅ {notice}</div>")
        };

        format!(
            "<!doctype html><html lang='ar' dir='rtl'><head><meta charset='utf-8'><meta name='viewport' content='width=device-width,initial-scale=1'>\
            <title>{srv} — لوحة تحكم المطور</title><style>\
            body{{margin:0;background:#090b12;color:#f8fafc;font-family:system-ui,-apple-system,sans-serif;padding:16px}}\
            .wrap{{max-width:860px;margin:0 auto}}\
            h1{{color:#f5c451;margin:0 0 6px;font-size:22px}}\
            .sub{{color:#94a3b8;font-size:13px;margin-bottom:16px}}\
            .grid{{display:grid;grid-template-columns:repeat(2,1fr);gap:10px;margin-bottom:16px}}\
            .stat{{background:#111827;border:1px solid #293548;border-radius:12px;padding:12px;text-align:center}}\
            .stat b{{font-size:22px;color:#f5c451;display:block;margin-bottom:2px}}\
            .card{{background:#111827;border:1px solid #293548;border-radius:14px;padding:14px;margin-bottom:14px}}\
            .card h2{{margin:0 0 10px;font-size:16px;color:#fde68a}}\
            input{{background:#0b1220;color:#fff;border:1px solid #334155;border-radius:8px;padding:10px 12px;width:100%;box-sizing:border-box;margin-bottom:8px;font-size:14px}}\
            button,.btn{{background:#f5c451;color:#090b12;border:none;border-radius:8px;padding:9px 14px;font-weight:800;cursor:pointer;text-decoration:none;display:inline-block;font-size:13px}}\
            .btn.r{{background:#ef4444;color:#fff}} .btn.g{{background:#10b981;color:#06281c}}\
            table{{width:100%;border-collapse:collapse;font-size:13px}}\
            th,td{{padding:8px;border-bottom:1px solid #1e293b;text-align:right}}\
            th{{color:#94a3b8;font-size:12px}}\
            .notice{{background:#1e3a2f;border:1px solid #10b981;color:#a7f3d0;padding:10px 12px;border-radius:10px;margin-bottom:14px;font-weight:700}}\
            </style></head><body><div class='wrap'>\
            <h1>👑 {srv} — لوحة تحكم المطور</h1>\
            <div class='sub'>المطور الرئيسي: <b>youcefdz</b> · المدن الآمنة (No-PK) مفعّلة · <a style='color:#38bdf8' href='/admin?key={key}'>🔄 تحديث</a></div>\
            {notice_html}\
            <div class='grid'>\
              <div class='stat'><b>{online_count}</b>اللاعبون المتصلون</div>\
              <div class='stat'><b>{total_acc}</b>إجمالي الحسابات</div>\
              <div class='stat'><b>{exp}x</b>سرعة التلفيل (EXP)</div>\
              <div class='stat'><b>{gold}x</b>مضاعف الذهب</div>\
            </div>\
            <div class='card'><h2>📢 بث إعلان عام لجميع اللاعبين</h2>\
              <form method='GET' action='/admin/announce'>\
                <input type='hidden' name='key' value='{key}'>\
                <input name='msg' placeholder='اكتب نص الإعلان ليظهر لكل اللاعبين داخل السيرفر...' required>\
                <button type='submit'>إرسال الإعلان الآن 📣</button>\
              </form>\
            </div>\
            <div class='card'><h2>👥 اللاعبون المتصلون حالياً ({online_count})</h2>\
              <div style='overflow-x:auto'><table><thead><tr><th>اللاعب</th><th>المستوى</th><th>الخريطة</th><th>الذهب</th><th>CPs</th><th>إجراءات</th></tr></thead>\
              <tbody>{rows}</tbody></table></div>\
            </div>\
            <div class='card'><h2>🚫 حظر / فك حظر حساب</h2>\
              <form method='GET' action='/admin/ban' style='display:flex;gap:8px;flex-wrap:wrap'>\
                <input type='hidden' name='key' value='{key}'>\
                <input name='target' placeholder='اكتب اسم الحساب...' style='flex:1;margin:0' required>\
                <button type='submit' name='op' value='ban' class='btn r'>🚫 حظر</button>\
                <button type='submit' name='op' value='unban' class='btn g'>✅ فك الحظر</button>\
              </form>\
            </div>\
            </div></body></html>"
        )
    }

    pub(super) fn command(&mut self, cid: u64, text: &str) -> bool {
        let Some(cmd) = text.strip_prefix('/') else { return false };
        if self.account_command(cid, cmd) {
            return true;
        }
        let name = self.players[&cid].h.name.clone();
        let acc = self.account_of(cid).or_else(|| {
            let a = &self.players[&cid].h.account;
            (!a.is_empty()).then(|| a.clone())
        });
        if !crate::config::is_gm(&name, acc.as_deref()) {
            return false;
        }
        let mut words = cmd.split_whitespace();
        let verb = words.next().unwrap_or("").to_lowercase();
        let rest_words: Vec<&str> = cmd.split_whitespace().skip(1).collect();
        let args: Vec<i64> = rest_words.iter().filter_map(|a| a.parse().ok()).collect();
        let arg = |i: usize| args.get(i).copied().unwrap_or(0).max(0);
        println!("[GM] {name}: /{cmd}");
        let reply = match verb.as_str() {
            "level" if arg(0) > 0 => self.gm_level(cid, arg(0).min(140) as u32),
            "tp" if args.len() == 3 => {
                self.change_map(cid, arg(0) as u32, arg(1) as i32, arg(2) as i32);
                format!("tp {} {} {}", arg(0), arg(1), arg(2))
            }
            "quest" => match self.d.quests.iter().position(|q| q.id == arg(0) as u32) {
                Some(i) => {
                    self.quest_accept(cid, i);
                    self.quest_guide(cid, true);
                    format!("quest {} {}", self.d.quests[i].id, self.d.quests[i].name)
                }
                None => format!("quest {} does not exist; the first one is {}", arg(0), self.d.quests.first().map_or(0, |q| q.id)),
            },
            "title" => self.gm_title(cid, arg(0) as u32),
            "ride" => {
                let on = !self.players[&cid].h.riding;
                self.ride(cid, on);
                format!("ride {on}")
            }
            "guild" => self.gm_guild(cid, &rest_words),
            "money" => {
                let p = self.players.get_mut(&cid).unwrap();
                p.h.money = arg(0) as u64;
                let id = p.h.id;
                self.send(cid, 0x27c0, &attrib(id, &[(4, arg(0) as u64)]));
                format!("money {}", arg(0))
            }
            "cps" | "emoney" => {
                let val = arg(0).min(u32::MAX as i64) as u32;
                let p = self.players.get_mut(&cid).unwrap();
                p.h.emoney = val;
                let id = p.h.id;
                self.send(cid, 0x27c0, &attrib(id, &[(29, val as u64)]));
                format!("CPs set to {val}")
            }
            "announce" | "bc" if !rest_words.is_empty() => {
                let msg = format!("[{} GM] {}", crate::config::server_name(), rest_words.join(" "));
                self.broadcast_system(&msg);
                format!("Announced: {msg}")
            }
            "kick" if !rest_words.is_empty() => self.kick_player(rest_words[0]),
            "ban" if !rest_words.is_empty() => self.ban_account(rest_words[0], true),
            "unban" if !rest_words.is_empty() => self.ban_account(rest_words[0], false),
            "rates" => format!(
                "{} | EXP: {}x | Gold: {}x | Meteor: {:.1}% | DB: {:.2}%",
                crate::config::server_name(),
                crate::config::exp_rate(),
                crate::config::gold_rate(),
                crate::config::meteor_chance() * 100.0,
                crate::config::db_chance() * 100.0
            ),
            "item" if arg(0) > 0 => {
                let (count, dur) = (arg(1).clamp(1, 999) as u32, arg(2).min(65535) as u16);
                self.give_item(cid, arg(0) as u32, count, dur);
                format!("item {} x{count} dur {dur}", arg(0))
            }
            "heal" => {
                self.revive(cid);
                "heal".into()
            }
            "new" => {
                let ip = rest_words.first().copied().filter(|a| a.parse::<std::net::IpAddr>().is_ok())
                    .map_or_else(|| self.players[&cid].addr.ip().to_string(), str::to_string);
                self.fresh.insert(ip.clone());
                format!("new: the next login from {ip} creates a character")
            }
            "who" => self.players.values().filter(|p| p.h.id != 0)
                .map(|p| format!("{} lv{} {}({},{})", p.h.name, p.h.level, p.h.map, p.h.x, p.h.y))
                .collect::<Vec<_>>().join(" | "),
            _ => HELP.into(),
        };
        self.send(cid, 0x27c3, &talk(2005, &reply));
        true
    }

    fn gm_level(&mut self, cid: u64, level: u32) -> String {
        let p = self.players.get_mut(&cid).unwrap();
        let c = self.classes.get(p.h.class);
        p.h.level = level;
        p.h.exp = 0;
        for i in 0..4 {
            p.h.stats[i] = c.base[i] + c.growth[i] * (level as u16 - 1);
        }
        p.h.hp = p.h.max_hp(c);
        p.h.mp = p.h.max_mp(c);
        let (id, map) = (p.h.id, p.h.map);
        self.sync_attribs(cid);
        self.learn_skills(cid);
        self.send_view(map, id, 0x27c0, &attrib(id, &[(12, level as u64)]));
        self.send_view(map, id, 0x273e, &Pb::new().v(1, id as u64).v(9, ms()).v(12, 92).v(14, level as u64).out());
        format!("level {level}")
    }
}
