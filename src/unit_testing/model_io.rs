//! 模型导入 / 导出测试。
//!
//! 用《西游记》第一至三回的**完整原文**作为测试数据(`Chapter` 表示"一章或多章连续剧情"),
//! 按"一次行动 = 一个 `NormalEvent`"的粒度拆分,尽量覆盖原文的主要信息:
//! 背景、实体关系、地点连接、状态变更、认知/知识、事件链分叉、分支 / 提交等嵌套结构。

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::model::{
    Branch, Change, Entity, EntityType, Event, EventStatus, GenerationSource, NormalEvent,
    Participant, Place, PlaceLink, Relation, Setting, Chapter, TimePoint, TimeType, Value, WorldRule,
};

const CH1: &str = "第一回 灵根育孕源流出 心性修持大道生";
const CH2: &str = "第二回 悟彻菩提真妙理 断魔归本合元神";
const CH3: &str = "第三回 四海千山皆拱伏 九幽十类尽除名";

// ---------------------------------------------------------------- 测试数据

/// 构造《西游记》第一至三回的结构化故事。
fn journey_to_the_west() -> Chapter {
    let mut story = Chapter::New("西游记·第一至三回");

    // 背景:时间类型 / 世界规则 / 设定条目
    story.TimeTypes.push(TimeType::New("章回"));
    story.TimeTypes.push(TimeType::New("回内序"));
    story.Rules.push(WorldRule::New("天地有秩序,仙、凡、幽冥各有司。"));
    story.Rules.push(WorldRule::New("修仙可长生,但需悟道修心。"));
    story.Rules.push(WorldRule::New(
        "灵台方寸山祖师可传长生之道、七十二般变化、筋斗云;卖弄神通者逐出师门,且不许提师门。",
    ));
    story.Rules.push(WorldRule::New(
        "花果山群猴约定:有本事入瀑布寻源、不伤身体者,拜他为王。",
    ));
    story.Rules.push(WorldRule::New(
        "定海神珍铁即如意金箍棒,重一万三千五百斤,可随心意大小长短。",
    ));
    story.Rules.push(WorldRule::New(
        "生死簿载众生寿数,勾销名字则不受阎王管辖。",
    ));
    story.Rules.push(WorldRule::New(
        "凡九窍者皆可修仙;玉帝可降招安圣旨,授官职以拘束。",
    ));
    story.Rules.push(WorldRule::New(
        "花果山铁板桥下水通东海龙宫。",
    ));

    story.Settings.push(Setting::New(
        "世界观",
        "四大部洲",
        "东胜神洲、西牛贺洲、南赡部洲、北俱芦洲。",
    ));
    story.Settings.push(Setting::New(
        "地理",
        "花果山",
        "东胜神洲傲来国海边的仙山,山顶仙石孕育石猴;铁板桥下水通东海龙宫。",
    ));
    story.Settings.push(Setting::New(
        "地理",
        "水帘洞",
        "花果山瀑布后的洞天福地,石碣镌『花果山福地,水帘洞洞天』。",
    ));
    story.Settings.push(Setting::New(
        "修行",
        "灵台方寸山",
        "西牛贺洲仙山,斜月三星洞所在,须菩提祖师道场。",
    ));
    story.Settings.push(Setting::New(
        "修行",
        "长生与神通",
        "祖师传长生之妙道、地煞七十二般变化、筋斗云(一筋斗十万八千里)。",
    ));
    story.Settings.push(Setting::New(
        "修行",
        "三灾利害",
        "丹成之后五百年雷灾、再五百年火灾(阴火)、再五百年风灾(赑风)。",
    ));
    story.Settings.push(Setting::New(
        "地理",
        "东海龙宫",
        "东海龙王敖广的水晶宫,海藏中有天河定底神珍铁。",
    ));
    story.Settings.push(Setting::New(
        "幽冥",
        "幽冥界与生死簿",
        "十代冥王所居,森罗殿掌生死簿;判官掌簿,勾销则不受管辖。",
    ));
    story.Settings.push(Setting::New(
        "天庭",
        "天庭与招安",
        "玉皇大帝居灵霄宝殿;太白金星建议招安,授官职以拘束妖仙。",
    ));
    story.Settings.push(Setting::New(
        "势力",
        "花果山猴群与七十二洞",
        "花果山猴群四万七千余口;七十二洞妖王归顺,每年献贡,四时点卯。",
    ));
    story.Settings.push(Setting::New(
        "势力",
        "四健将与六王",
        "四老猴封为马流二元帅、崩芭二将军;悟空与牛魔王等六王结为七兄弟。",
    ));

    // ---------------- 实体(先建 Arc,再回填 Weak 关系) ----------------

    let mut wukong = Entity::New("孙悟空", EntityType::Role);
    wukong.Description =
        "东胜神洲傲来国花果山仙石所产石猴;称美猴王,拜须菩提祖师为师,得名孙悟空;后闹龙宫、销死籍。"
            .into();
    wukong.Knowledge = vec![
        "由花果山仙石孕育而生".into(),
        "入瀑布发现水帘洞,被群猴尊为美猴王".into(),
        "漂洋过海至南赡部洲、西牛贺洲,访道八九年".into(),
        "拜灵台方寸山斜月三星洞须菩提祖师为师,得姓孙、法名悟空".into(),
        "学成长生之妙道、七十二般变化、筋斗云".into(),
        "因卖弄变松树被祖师逐出师门,禁提师门".into(),
        "回花果山斩杀混世魔王,救回被摄小猴".into(),
        "在东海龙宫取得如意金箍棒(一万三千五百斤)与披挂".into(),
        "大闹幽冥界,勾销猴属生死簿".into(),
        "玉帝派太白金星下界招安".into(),
    ];
    wukong.Base.Base.insert("名号".into(), Value::Text("石猴".into()));
    wukong.Base.Base.insert("存在".into(), Value::Bool(true));
    wukong.Base.Base.insert("位置".into(), Value::Text("花果山".into()));

    let mut bodhi = Entity::New("须菩提祖师", EntityType::Role);
    bodhi.Description = "灵台方寸山斜月三星洞祖师,传悟空长生、变化、筋斗云,后逐其出师门。".into();
    bodhi.Knowledge = vec![
        "悟空是天地生成的石猴".into(),
        "传悟空长生之妙道、七十二般变化、筋斗云".into(),
        "因悟空卖弄,逐其出师门并禁提师门".into(),
    ];

    let mut mowang = Entity::New("混世魔王", EntityType::Role);
    mowang.Description = "居直北下水脏洞,欺压花果山猴群,抢家火、摄小猴,后被悟空斩杀。".into();
    mowang.Base.Base.insert("存活".into(), Value::Bool(true));
    mowang.Base.Base.insert("居所".into(), Value::Text("水脏洞".into()));

    let mut dragon_e = Entity::New("东海龙王敖广", EntityType::Role);
    dragon_e.Description = "东海龙宫之主,献兵器披挂,后被悟空索宝,上表玉帝。".into();
    dragon_e.Knowledge = vec![
        "海藏中有天河定底神珍铁(如意金箍棒)".into(),
        "悟空强索兵器与披挂".into(),
        "与南海、北海、西海龙王为兄弟".into(),
    ];

    let mut dragon_s = Entity::New("南海龙王敖钦", EntityType::Role);
    dragon_s.Description = "四海龙王之一,有凤翅紫金冠;初欲点兵,后主张凑披挂上奏。".into();
    let mut dragon_n = Entity::New("北海龙王敖顺", EntityType::Role);
    dragon_n.Description = "四海龙王之一,献藕丝步云履。".into();
    let mut dragon_w = Entity::New("西海龙王敖闰", EntityType::Role);
    dragon_w.Description = "四海龙王之一,献锁子黄金甲,主张凑披挂后启奏上天。".into();

    let mut venus = Entity::New("太白金星", EntityType::Role);
    venus.Description = "天庭太白长庚星,建议玉帝招安悟空,并奉旨下界宣诏。".into();
    venus.Knowledge = vec!["建议以招安授官拘束悟空".into()];

    let mut jade = Entity::New("玉皇大帝", EntityType::Role);
    jade.Description = "高天上圣大慈仁者玉皇大天尊玄穹高上帝,居灵霄宝殿,准太白金星招安之议。".into();

    let mut qianli = Entity::New("千里眼", EntityType::Role);
    qianli.Description = "天庭神将,能观下界;与顺风耳同报石猴出身。".into();
    let mut shunfeng = Entity::New("顺风耳", EntityType::Role);
    shunfeng.Description = "天庭神将,能听下界;与千里眼同报石猴出身。".into();

    let mut tongbei = Entity::New("通背猿猴", EntityType::Role);
    tongbei.Description = "花果山猴群中的通背猿猴,告知美猴王佛、仙、神圣三者不伏阎王。".into();

    let mut four_monkeys = Entity::New("四老猴", EntityType::Organization);
    four_monkeys.Description =
        "花果山四个老猴:两个赤尻马猴、两个通背猿猴;后封马流二元帅、崩芭二将军。".into();

    let mut monkeys = Entity::New("花果山猴群", EntityType::Organization);
    monkeys.Description = "花果山水帘洞猴群,四万七千余口;拥戴美猴王,后被混世魔王欺压。".into();
    monkeys.Knowledge = vec!["混世魔王强占水帘洞、抢家火、摄小猴".into()];

    let mut seventytwo = Entity::New("七十二洞妖王", EntityType::Organization);
    seventytwo.Description = "花果山满山怪兽:狼虫虎豹、狮象狻猊等七十二洞妖王,归顺猴王。".into();

    let mut yama = Entity::New("十代冥王", EntityType::Organization);
    yama.Description =
        "阴间天子十代冥王:秦广王、楚江王、宋帝王、仵官王、阎罗王、平等王、泰山王、都市王、卞城王、转轮王。"
            .into();
    yama.Knowledge = vec!["孙悟空大闹森罗殿,勾销猴属生死簿".into()];

    let mut judge = Entity::New("判官", EntityType::Role);
    judge.Description = "幽冥森罗殿掌案判官,取生死簿供悟空查看。".into();

    let mut hookmen = Entity::New("勾死人", EntityType::Role);
    hookmen.Description = "幽冥差役,持批文勾取孙悟空魂魄,被悟空打为肉酱。".into();

    let mut six_kings = Entity::New("六王", EntityType::Organization);
    six_kings.Description =
        "牛魔王、蛟魔王、鹏魔王、狮驼王、猕猴王、禺狨王;与美猴王结为七兄弟。".into();

    let mut xiantong = Entity::New("仙童", EntityType::Role);
    xiantong.Description = "斜月三星洞仙童,奉祖师之命开门接待修行者。".into();

    let mut qiaofu = Entity::New("樵夫", EntityType::Role);
    qiaofu.Description = "灵台方寸山附近樵夫,唱《满庭芳》,为美猴王指路。".into();

    let mut dizang = Entity::New("地藏王菩萨", EntityType::Role);
    dizang.Description = "幽冥教主,十代冥王往翠云宫拜见,具表上奏玉帝。".into();

    let mut staff = Entity::New("如意金箍棒", EntityType::Item);
    staff.Description = "原为天河定底神珍铁,重一万三千五百斤,两头金箍中间乌铁,可随意大小。".into();

    let mut ledger = Entity::New("生死簿", EntityType::Item);
    ledger.Description = "幽冥十类簿子之一,载猴属名字与寿数;悟空勾销猴属名号。".into();

    // 包成 Arc(关系回填阶段需要唯一可变引用)
    let mut wukong = Arc::new(wukong);
    let bodhi = Arc::new(bodhi);
    let mowang = Arc::new(mowang);
    let dragon_e = Arc::new(dragon_e);
    let mut dragon_s = Arc::new(dragon_s);
    let mut dragon_n = Arc::new(dragon_n);
    let mut dragon_w = Arc::new(dragon_w);
    let venus = Arc::new(venus);
    let mut jade = Arc::new(jade);
    let qianli = Arc::new(qianli);
    let shunfeng = Arc::new(shunfeng);
    let tongbei = Arc::new(tongbei);
    let mut four_monkeys = Arc::new(four_monkeys);
    let mut monkeys = Arc::new(monkeys);
    let mut seventytwo = Arc::new(seventytwo);
    let yama = Arc::new(yama);
    let judge = Arc::new(judge);
    let hookmen = Arc::new(hookmen);
    let six_kings = Arc::new(six_kings);
    let xiantong = Arc::new(xiantong);
    let qiaofu = Arc::new(qiaofu);
    let mut dizang = Arc::new(dizang);
    let mut staff = Arc::new(staff);
    let mut ledger = Arc::new(ledger);

    // 关系(全部在推入 story 前回填,保证强引用唯一)
    link_entity(&mut wukong, &bodhi, "师徒", "灵台方寸山拜师学艺");
    link_entity(&mut wukong, &mowang, "仇敌", "学成归来斩杀混世魔王");
    link_entity(&mut wukong, &dragon_e, "借宝", "东海龙宫取得金箍棒与披挂");
    link_entity(&mut wukong, &yama, "敌对", "大闹森罗殿,勾销生死簿");
    link_entity(&mut wukong, &venus, "招安", "太白金星下界宣诏");
    link_entity(&mut wukong, &six_kings, "结义", "与六王结为七兄弟");
    link_entity(&mut monkeys, &wukong, "拥戴", "尊其为美猴王");
    link_entity(&mut seventytwo, &wukong, "归顺", "参拜猴王为尊");
    link_entity(&mut four_monkeys, &wukong, "辅佐", "四老猴献计并受封健将");
    link_entity(&mut dragon_s, &dragon_e, "兄弟", "四海龙王之兄弟");
    link_entity(&mut dragon_n, &dragon_e, "兄弟", "四海龙王之兄弟");
    link_entity(&mut dragon_w, &dragon_e, "兄弟", "四海龙王之兄弟");
    link_entity(&mut jade, &wukong, "招安", "准太白金星之议,降旨招安");
    link_entity(&mut dizang, &yama, "教化", "幽冥教主,十王往翠云宫拜见");
    link_entity(&mut staff, &wukong, "所属", "悟空自东海海藏取得");
    link_entity(&mut ledger, &yama, "掌管", "十代冥王所掌生死簿");

    story.Entities.push(wukong.clone());
    story.Entities.push(bodhi.clone());
    story.Entities.push(mowang.clone());
    story.Entities.push(dragon_e.clone());
    story.Entities.push(dragon_s.clone());
    story.Entities.push(dragon_n.clone());
    story.Entities.push(dragon_w.clone());
    story.Entities.push(venus.clone());
    story.Entities.push(jade.clone());
    story.Entities.push(qianli.clone());
    story.Entities.push(shunfeng.clone());
    story.Entities.push(tongbei.clone());
    story.Entities.push(four_monkeys.clone());
    story.Entities.push(monkeys.clone());
    story.Entities.push(seventytwo.clone());
    story.Entities.push(yama.clone());
    story.Entities.push(judge.clone());
    story.Entities.push(hookmen.clone());
    story.Entities.push(six_kings.clone());
    story.Entities.push(xiantong.clone());
    story.Entities.push(qiaofu.clone());
    story.Entities.push(dizang.clone());
    story.Entities.push(staff);
    story.Entities.push(ledger);

    // ---------------- 地点 ----------------

    let mut huaguo = Arc::new(place(
        "花果山",
        "东胜神洲傲来国海边的仙山,山顶仙石孕育石猴。",
        &[("洲", "东胜神洲"), ("国", "傲来国")],
    ));
    let shuilian = Arc::new(place(
        "水帘洞",
        "花果山瀑布后的洞天福地。",
        &[("位置", "瀑布之后")],
    ));
    let mut haishang = Arc::new(place("海上", "美猴王编筏渡海之处。", &[("域", "东海")]));
    let mut nanshan = Arc::new(place(
        "南赡部洲",
        "美猴王渡海所至,学人礼人话、访道八九年。",
        &[("洲", "南赡部洲")],
    ));
    let mut xiniu = Arc::new(place(
        "西牛贺洲",
        "美猴王渡西海所至,灵台方寸山在此。",
        &[("洲", "西牛贺洲")],
    ));
    let mut lingtai = Arc::new(place(
        "灵台方寸山",
        "西牛贺洲仙山,斜月三星洞所在。",
        &[("洲", "西牛贺洲")],
    ));
    let xieyue = Arc::new(place(
        "斜月三星洞",
        "须菩提祖师道场,悟空学艺、得名、被逐之地。",
        &[("位置", "灵台方寸山山门之内")],
    ));
    let lantaoshan = Arc::new(place(
        "烂桃山",
        "斜月三星洞后山,悟空打柴吃桃七次,故知约七年。",
        &[("位置", "三星洞后")],
    ));
    let aolai = Arc::new(place(
        "傲来国",
        "花果山东去二百里水面的城池,有兵器馆武库。",
        &[("国", "傲来国")],
    ));
    let shuizang = Arc::new(place(
        "水脏洞",
        "直北下混世魔王洞府,后被悟空烧毁。",
        &[("位置", "花果山直北下")],
    ));
    let mut donghai = Arc::new(place("东海", "四海之一,花果山铁板桥下水通东海龙宫。", &[("海域", "东海")]));
    let longgong = Arc::new(place(
        "东海龙宫",
        "东海龙王敖广的水晶宫,海藏中有定海神珍铁。",
        &[("海域", "东海"), ("位置", "海底")],
    ));
    let mut youming = Arc::new(place(
        "幽冥界",
        "地府所在,城上铁牌『幽冥界』。",
        &[("界", "幽冥")],
    ));
    let senluo = Arc::new(place(
        "森罗殿",
        "幽冥十代冥王理事之处,判官取生死簿于此。",
        &[("位置", "幽冥界城中")],
    ));
    let mut tianting = Arc::new(place(
        "天庭",
        "玉帝所居天界,南天门、通明殿、灵霄宝殿。",
        &[("界", "天")],
    ));
    let lingxiao = Arc::new(place(
        "灵霄宝殿",
        "玉帝早朝、宣诏、议事之所。",
        &[("位置", "天庭")],
    ));
    let cuiyun = Arc::new(place(
        "翠云宫",
        "地藏王菩萨居所,十代冥王往拜并商议启表。",
        &[("位置", "幽冥界")],
    ));

    link_place(&mut huaguo, &shuilian, "通道", "瀑布后别有洞天");
    link_place(&mut huaguo, &aolai, "水路", "东去二百里水面即傲来国");
    link_place(&mut huaguo, &donghai, "水路", "铁板桥下水通东海龙宫");
    link_place(&mut huaguo, &shuizang, "陆路", "直北下即水脏洞");
    link_place(&mut huaguo, &youming, "勾魂", "幽冥差役勾魂至花果山");
    link_place(&mut huaguo, &nanshan, "渡海", "美猴王漂洋过海至南赡部洲");
    link_place(&mut nanshan, &xiniu, "渡海", "再渡西海至西牛贺洲");
    link_place(&mut xiniu, &lingtai, "陆路", "西牛贺洲仙山");
    link_place(&mut lingtai, &xieyue, "通道", "山门之内");
    link_place(&mut lingtai, &lantaoshan, "山路", "三星洞后打柴处");
    link_place(&mut donghai, &longgong, "水路", "海底水晶宫");
    link_place(&mut youming, &senluo, "城内", "幽冥界城中森罗殿");
    link_place(&mut youming, &cuiyun, "城内", "地藏王菩萨翠云宫");
    link_place(&mut tianting, &lingxiao, "朝会", "灵霄宝殿");
    link_place(&mut haishang, &nanshan, "渡海", "筏至南赡部洲岸");
    link_place(&mut haishang, &xiniu, "渡海", "再渡西海");

    story.Places.push(huaguo.clone());
    story.Places.push(shuilian.clone());
    story.Places.push(haishang.clone());
    story.Places.push(nanshan.clone());
    story.Places.push(xiniu.clone());
    story.Places.push(lingtai.clone());
    story.Places.push(xieyue.clone());
    story.Places.push(lantaoshan.clone());
    story.Places.push(aolai.clone());
    story.Places.push(shuizang.clone());
    story.Places.push(donghai.clone());
    story.Places.push(longgong.clone());
    story.Places.push(youming.clone());
    story.Places.push(senluo.clone());
    story.Places.push(tianting.clone());
    story.Places.push(lingxiao.clone());
    story.Places.push(cuiyun.clone());

    // ---------------- 分支 ----------------

    let main = story.Chain.AddBranch("主线");

    // ---------------- 事件(一回内一次行动 = 一个 NormalEvent) ----------------

    let mut events: Vec<Arc<Event>> = Vec::new();

    // 第一回:开篇的世界观与花果山(原文片段)
    let _ = add_event(
        &mut events,
        "天地开辟与花果山",
        "开篇诗、天地之数十二会、四大部洲与花果山形胜。",
        vec![],
        Some(huaguo.clone()),
        &main,
        CH1,
        "00",
    );

    // 第一回
    let _ = add_event(
        &mut events,
        "石猴出世",
        "花果山仙石产石卵,见风化石猴,目运金光射冲斗府。",
        vec![participant(&wukong, vec![
            chg("存在", Value::Bool(true)),
            chg("位置", txt("花果山")),
        ])],
        Some(huaguo.clone()),
        &main,
        CH1,
        "01",
    );
    let _ = add_event(
        &mut events,
        "玉帝命千里眼顺风耳观听",
        "玉帝见金光,命千里眼、顺风耳查看,知仙石产猴。",
        vec![
            participant(&jade, vec![]),
            participant(&qianli, vec![]),
            participant(&shunfeng, vec![]),
        ],
        Some(lingxiao.clone()),
        &main,
        CH1,
        "02",
    );
    let _ = add_event(
        &mut events,
        "石猴山中生活",
        "石猴食草木饮涧泉,与狼虫虎豹猕猿为伴。",
        vec![participant(&wukong, vec![]), participant(&monkeys, vec![])],
        Some(huaguo.clone()),
        &main,
        CH1,
        "03",
    );
    let _ = add_event(
        &mut events,
        "群猴避暑嬉戏",
        "群猴松阴下顽耍,跳树攀枝、采花觅果。",
        vec![participant(&monkeys, vec![]), participant(&wukong, vec![])],
        Some(huaguo.clone()),
        &main,
        CH1,
        "04",
    );
    let _ = add_event(
        &mut events,
        "群猴溯涧寻源见瀑布",
        "群猴顺涧寻源,至瀑布飞泉。",
        vec![participant(&monkeys, vec![])],
        Some(huaguo.clone()),
        &main,
        CH1,
        "05",
    );
    let _ = add_event(
        &mut events,
        "众猴约定入瀑拜王",
        "众猴约定:入瀑布寻源不伤身者,拜他为王。",
        vec![participant(&monkeys, vec![]), participant(&wukong, vec![])],
        Some(huaguo.clone()),
        &main,
        CH1,
        "06",
    );
    let _ = add_event(
        &mut events,
        "石猴跃入瀑布发现水帘洞",
        "石猴跃入瀑布,见铁板桥、石房石碣,知是洞天福地。",
        vec![participant(&wukong, vec![chg("位置", txt("水帘洞"))])],
        Some(shuilian.clone()),
        &main,
        CH1,
        "07",
    );
    let _ = add_event(
        &mut events,
        "石猴领群猴入洞安家",
        "石猴出洞报信,领群猴入水帘洞安家。",
        vec![participant(&wukong, vec![]), participant(&monkeys, vec![])],
        Some(shuilian.clone()),
        &main,
        CH1,
        "08",
    );
    let _ = add_event(
        &mut events,
        "群猴拜石猴为美猴王",
        "群猴序齿排班,拜石猴为千岁大王,称美猴王。",
        vec![
            participant(&monkeys, vec![]),
            participant(&wukong, vec![
                chg("名号", txt("美猴王")),
                chg("身份", txt("猴王")),
            ]),
        ],
        Some(shuilian.clone()),
        &main,
        CH1,
        "09",
    );
    let _ = add_event(
        &mut events,
        "美猴王享乐忽忧生死",
        "美猴王享乐三五百年,忽忧年老血衰被阎王管。",
        vec![participant(&wukong, vec![chg("目标", txt("求长生"))])],
        Some(huaguo.clone()),
        &main,
        CH1,
        "10",
    );
    let _ = add_event(
        &mut events,
        "通背猿猴说三等人不伏阎王",
        "通背猿猴言佛、仙、神圣三者躲过轮回,不伏阎王。",
        vec![
            participant(&tongbei, vec![]),
            participant(&wukong, vec![chg("目标", txt("访佛仙神圣"))]),
        ],
        Some(huaguo.clone()),
        &main,
        CH1,
        "11",
    );
    let _ = add_event(
        &mut events,
        "美猴王辞众编筏渡海",
        "美猴王辞别群猴,编筏趁天风渡南赡部洲。",
        vec![
            participant(&wukong, vec![chg("位置", txt("海上"))]),
            participant(&monkeys, vec![]),
        ],
        Some(haishang.clone()),
        &main,
        CH1,
        "12",
    );
    let _ = add_event(
        &mut events,
        "抵南赡部洲学人礼人话",
        "美猴王抵南赡部洲,学人礼人话,访道八九年。",
        vec![
            participant(&wukong, vec![chg("位置", txt("南赡部洲"))]),
        ],
        Some(nanshan.clone()),
        &main,
        CH1,
        "13",
    );
    let _ = add_event(
        &mut events,
        "渡西海至西牛贺洲遇樵夫",
        "美猴王渡西海至西牛贺洲,遇樵夫指路灵台方寸山。",
        vec![
            participant(&wukong, vec![chg("位置", txt("西牛贺洲"))]),
            participant(&qiaofu, vec![]),
        ],
        Some(lingtai.clone()),
        &main,
        CH1,
        "14",
    );
    let _ = add_event(
        &mut events,
        "至斜月三星洞仙童引入",
        "美猴王至斜月三星洞,仙童奉祖师命引入。",
        vec![
            participant(&wukong, vec![]),
            participant(&xiantong, vec![]),
            participant(&bodhi, vec![]),
        ],
        Some(xieyue.clone()),
        &main,
        CH1,
        "15",
    );
    let _ = add_event(
        &mut events,
        "拜见须菩提祖师",
        "悟空倒身下拜,祖师问来历,疑东胜神洲隔两海一洲。",
        vec![
            participant(&wukong, vec![chg("师徒", txt("须菩提祖师"))]),
            participant(&bodhi, vec![]),
        ],
        Some(xieyue.clone()),
        &main,
        CH1,
        "16",
    );
    let _ = add_event(
        &mut events,
        "祖师赐姓孙法名悟空",
        "祖师取猢狲之姓,按悟字辈赐法名孙悟空。",
        vec![
            participant(&wukong, vec![
                chg("名号", txt("孙悟空")),
                chg("姓氏", txt("孙")),
            ]),
            participant(&bodhi, vec![]),
        ],
        Some(xieyue.clone()),
        &main,
        CH1,
        "17",
    );

    // 第二回
    let _ = add_event(
        &mut events,
        "悟空洞中打杂六七年",
        "悟空随众师兄学言语礼貌,闲时扫地锄园、挑水运浆,不觉六七年。",
        vec![participant(&wukong, vec![]), participant(&bodhi, vec![])],
        Some(xieyue.clone()),
        &main,
        CH2,
        "01",
    );
    let _ = add_event(
        &mut events,
        "祖师登坛讲道",
        "祖师登坛讲大道,天花乱坠,悟空闻讲手舞足蹈。",
        vec![
            participant(&bodhi, vec![]),
            participant(&wukong, vec![]),
            participant(&four_monkeys, vec![]),
        ],
        Some(xieyue.clone()),
        &main,
        CH2,
        "02",
    );
    let _ = add_event(
        &mut events,
        "祖师问学何道,悟空拒术流静动",
        "祖师试术、流、静、动四门,悟空问可得长生否,皆不学。",
        vec![
            participant(&bodhi, vec![]),
            participant(&wukong, vec![chg("道心", txt("只求长生"))]),
        ],
        Some(xieyue.clone()),
        &main,
        CH2,
        "03",
    );
    let _ = add_event(
        &mut events,
        "祖师打三下倒背手关门",
        "祖师持戒尺打悟空头三下,倒背手入内关门;悟空悟暗谜。",
        vec![
            participant(&bodhi, vec![]),
            participant(&wukong, vec![chg("悟暗谜", Value::Bool(true))]),
        ],
        Some(xieyue.clone()),
        &main,
        CH2,
        "04",
    );
    let _ = add_event(
        &mut events,
        "三更后门求法",
        "悟空子时起身,从后门入,跪于祖师榻前求法。",
        vec![participant(&wukong, vec![]), participant(&bodhi, vec![])],
        Some(xieyue.clone()),
        &main,
        CH2,
        "05",
    );
    let _ = add_event(
        &mut events,
        "祖师传长生之妙道",
        "祖师传『显密圆通真妙诀』,悟空记口诀,得长生之道。",
        vec![
            participant(&wukong, vec![chg("长生", Value::Bool(true))]),
            participant(&bodhi, vec![]),
        ],
        Some(xieyue.clone()),
        &main,
        CH2,
        "06",
    );
    let _ = add_event(
        &mut events,
        "三年后祖师说三灾利害",
        "三年后祖师告知三灾:雷灾、火灾(阴火)、风灾(赑风)。",
        vec![participant(&bodhi, vec![]), participant(&wukong, vec![])],
        Some(xieyue.clone()),
        &main,
        CH2,
        "07",
    );
    let _ = add_event(
        &mut events,
        "祖师传七十二般变化",
        "祖师传地煞七十二般变化,悟空学成。",
        vec![
            participant(&wukong, vec![chg("神通", lst(&["七十二变"]))]),
            participant(&bodhi, vec![]),
        ],
        Some(xieyue.clone()),
        &main,
        CH2,
        "08",
    );
    let _ = add_event(
        &mut events,
        "祖师传筋斗云",
        "祖师就悟空之势传筋斗云,一筋斗十万八千里。",
        vec![
            participant(&wukong, vec![chg(
                "神通",
                lst(&["长生之术", "七十二变", "筋斗云"]),
            )]),
            participant(&bodhi, vec![]),
        ],
        Some(xieyue.clone()),
        &main,
        CH2,
        "09",
    );
    let _ = add_event(
        &mut events,
        "悟空卖弄变松树",
        "悟空应众师兄之请,变作松树,众人喝彩惊动祖师。",
        vec![participant(&wukong, vec![]), participant(&four_monkeys, vec![])],
        Some(xieyue.clone()),
        &main,
        CH2,
        "10",
    );
    let _ = add_event(
        &mut events,
        "祖师斥卖弄逐出师门",
        "祖师斥悟空卖弄,逐出师门,禁提师门。",
        vec![
            participant(&wukong, vec![
                chg("师徒", txt("决裂")),
                chg("位置", txt("离开三星洞")),
            ]),
            participant(&bodhi, vec![]),
        ],
        Some(xieyue.clone()),
        &main,
        CH2,
        "11",
    );
    let _ = add_event(
        &mut events,
        "悟空纵筋斗云回花果山",
        "悟空拜辞祖师,纵筋斗云,一个时辰回花果山水帘洞。",
        vec![participant(&wukong, vec![chg("位置", txt("花果山"))])],
        Some(huaguo.clone()),
        &main,
        CH2,
        "12",
    );
    let _ = add_event(
        &mut events,
        "群猴诉混世魔王欺虐",
        "群猴诉混世魔王强占水帘洞、抢家火、摄小猴。",
        vec![participant(&wukong, vec![]), participant(&monkeys, vec![])],
        Some(huaguo.clone()),
        &main,
        CH2,
        "13",
    );
    let _ = add_event(
        &mut events,
        "悟空至水脏洞挑战",
        "悟空纵筋斗至直北下水脏洞,叫阵混世魔王。",
        vec![
            participant(&wukong, vec![]),
            participant(&mowang, vec![]),
        ],
        Some(shuizang.clone()),
        &main,
        CH2,
        "14",
    );
    let _ = add_event(
        &mut events,
        "悟空与混世魔王交战",
        "魔王与悟空交战,悟空拔毫毛变三二百小猴围困魔王。",
        vec![
            participant(&wukong, vec![]),
            participant(&mowang, vec![]),
        ],
        Some(shuizang.clone()),
        &main,
        CH2,
        "15",
    );
    let _ = add_event(
        &mut events,
        "斩杀混世魔王烧水脏洞",
        "悟空夺刀斩杀魔王,剿灭妖精,火烧水脏洞,救回小猴。",
        vec![
            participant(&wukong, vec![]),
            participant(&mowang, vec![chg("存活", Value::Bool(false))]),
            participant(&monkeys, vec![]),
        ],
        Some(shuizang.clone()),
        &main,
        CH2,
        "16",
    );
    let _ = add_event(
        &mut events,
        "悟空带众猴回花果山述学道",
        "悟空带众猴回花果山,述南赡部洲、西牛贺洲学道得姓。",
        vec![
            participant(&wukong, vec![chg("位置", txt("花果山"))]),
            participant(&monkeys, vec![]),
        ],
        Some(huaguo.clone()),
        &main,
        CH2,
        "17",
    );

    // 第三回
    let _ = add_event(
        &mut events,
        "悟空操演猴兵",
        "悟空夺大刀,教小猴砍竹为标、削木为刀,操演猴兵。",
        vec![participant(&wukong, vec![]), participant(&monkeys, vec![])],
        Some(huaguo.clone()),
        &main,
        CH3,
        "01",
    );
    let _ = add_event(
        &mut events,
        "四老猴建议去傲来国取兵器",
        "四老猴言傲来国有金银铜铁匠作,可买或造兵器。",
        vec![
            participant(&wukong, vec![]),
            participant(&four_monkeys, vec![]),
        ],
        Some(huaguo.clone()),
        &main,
        CH3,
        "02",
    );
    let _ = add_event(
        &mut events,
        "悟空至傲来国施风搬兵器",
        "悟空纵筋斗至傲来国,施狂风惊散军民,入武库搬尽兵器。",
        vec![participant(&wukong, vec![]), participant(&monkeys, vec![])],
        Some(aolai.clone()),
        &main,
        CH3,
        "03",
    );
    let _ = add_event(
        &mut events,
        "群猴领兵器操演",
        "悟空将兵器堆于山前,群猴抢刀夺剑,次日排营,共四万七千余口。",
        vec![participant(&wukong, vec![]), participant(&monkeys, vec![])],
        Some(huaguo.clone()),
        &main,
        CH3,
        "04",
    );
    let _ = add_event(
        &mut events,
        "七十二洞妖王归顺",
        "七十二洞妖王来参拜猴王为尊,每年献贡,四时点卯。",
        vec![
            participant(&wukong, vec![]),
            participant(&seventytwo, vec![chg("归属", txt("花果山"))]),
        ],
        Some(huaguo.clone()),
        &main,
        CH3,
        "05",
    );
    let _ = add_event(
        &mut events,
        "悟空嫌刀不趁手,四猴提龙宫",
        "悟空嫌大刀不趁手,四老猴言铁板桥下水通东海龙宫。",
        vec![
            participant(&wukong, vec![]),
            participant(&four_monkeys, vec![]),
        ],
        Some(huaguo.clone()),
        &main,
        CH3,
        "06",
    );
    let _ = add_event(
        &mut events,
        "悟空入东海,龙王出迎",
        "悟空使闭水法入东海,夜叉通报,东海龙王敖广出迎。",
        vec![
            participant(&wukong, vec![chg("位置", txt("东海龙宫"))]),
            participant(&dragon_e, vec![]),
        ],
        Some(longgong.clone()),
        &main,
        CH3,
        "07",
    );
    let _ = add_event(
        &mut events,
        "龙王献三兵器皆不合",
        "龙王献大捍刀、九股叉、方天戟,悟空皆嫌轻不趁手。",
        vec![
            participant(&wukong, vec![]),
            participant(&dragon_e, vec![]),
        ],
        Some(longgong.clone()),
        &main,
        CH3,
        "08",
    );
    let _ = add_event(
        &mut events,
        "龙婆龙女提定海神珍铁",
        "龙婆龙女言海藏中定海神珍铁近日放光,该遇此圣。",
        vec![
            participant(&dragon_e, vec![]),
            participant(&wukong, vec![]),
        ],
        Some(longgong.clone()),
        &main,
        CH3,
        "09",
    );
    let _ = add_event(
        &mut events,
        "悟空取定海神针得如意金箍棒",
        "悟空取定海神珍铁,随心意变化,得如意金箍棒(一万三千五百斤)。",
        vec![
            participant(&wukong, vec![chg("兵器", txt("如意金箍棒"))]),
            participant(&dragon_e, vec![]),
        ],
        Some(longgong.clone()),
        &main,
        CH3,
        "10",
    );
    let _ = add_event(
        &mut events,
        "悟空索披挂,龙王擂鼓召三海龙王",
        "悟空索披挂,龙王擂鼓撞钟,召南海、北海、西海龙王。",
        vec![
            participant(&wukong, vec![]),
            participant(&dragon_e, vec![]),
        ],
        Some(longgong.clone()),
        &main,
        CH3,
        "11",
    );
    let _ = add_event(
        &mut events,
        "三海龙王凑披挂",
        "三海龙王凑齐凤翅紫金冠、锁子黄金甲、藕丝步云履。",
        vec![
            participant(&wukong, vec![chg(
                "披挂",
                lst(&["凤翅紫金冠", "锁子黄金甲", "藕丝步云履"]),
            )]),
            participant(&dragon_e, vec![]),
            participant(&dragon_s, vec![]),
            participant(&dragon_n, vec![]),
            participant(&dragon_w, vec![]),
        ],
        Some(longgong.clone()),
        &main,
        CH3,
        "12",
    );
    let _ = add_event(
        &mut events,
        "悟空回花果山展示金箍棒",
        "悟空回花果山,演示金箍棒大小变化,使法天象地神通。",
        vec![
            participant(&wukong, vec![chg("位置", txt("花果山"))]),
            participant(&monkeys, vec![]),
            participant(&seventytwo, vec![]),
        ],
        Some(huaguo.clone()),
        &main,
        CH3,
        "13",
    );
    let _ = add_event(
        &mut events,
        "封四健将,结交六王",
        "悟空封四老猴为健将,与牛魔王等六王结为七兄弟。",
        vec![
            participant(&wukong, vec![chg("结义", txt("六王"))]),
            participant(&four_monkeys, vec![]),
            participant(&six_kings, vec![]),
        ],
        Some(huaguo.clone()),
        &main,
        CH3,
        "14",
    );
    let _ = add_event(
        &mut events,
        "宴饮醉卧,被勾魂至幽冥界",
        "悟空宴请六王,酩酊大醉,睡中被勾死人勾魂至幽冥界。",
        vec![
            participant(&wukong, vec![chg("位置", txt("幽冥界"))]),
            participant(&hookmen, vec![]),
            participant(&six_kings, vec![]),
        ],
        Some(youming.clone()),
        &main,
        CH3,
        "15",
    );
    let _ = add_event(
        &mut events,
        "打杀勾死人,打入森罗殿",
        "悟空掣金箍棒打杀勾死人,打入幽冥城中。",
        vec![
            participant(&wukong, vec![]),
            participant(&hookmen, vec![]),
            participant(&yama, vec![]),
        ],
        Some(senluo.clone()),
        &main,
        CH3,
        "16",
    );
    let _ = add_event(
        &mut events,
        "十代冥王出迎报名",
        "十代冥王出迎,报名秦广王、楚江王等十王。",
        vec![participant(&wukong, vec![]), participant(&yama, vec![])],
        Some(senluo.clone()),
        &main,
        CH3,
        "17",
    );
    let _ = add_event(
        &mut events,
        "判官取生死簿,悟空查看",
        "判官取生死簿,悟空查到魂字一千三百五十号,注寿三百四十二岁。",
        vec![
            participant(&wukong, vec![]),
            participant(&judge, vec![]),
            participant(&yama, vec![]),
        ],
        Some(senluo.clone()),
        &main,
        CH3,
        "18",
    );
    let branch_point = add_event(
        &mut events,
        "勾销猴属生死簿",
        "悟空取笔勾销猴属名字,打出幽冥界;十王往翠云宫拜地藏王菩萨。",
        vec![
            participant(&wukong, vec![chg("已销生死簿", Value::Bool(true))]),
            participant(&judge, vec![]),
            participant(&yama, vec![]),
            participant(&dizang, vec![]),
        ],
        Some(senluo.clone()),
        &main,
        CH3,
        "19",
    );
    let _ = add_event(
        &mut events,
        "悟空醒来告知众猴",
        "悟空醒来,方知是南柯一梦,告知众猴已勾销生死簿。",
        vec![
            participant(&wukong, vec![chg("位置", txt("花果山"))]),
            participant(&four_monkeys, vec![]),
            participant(&monkeys, vec![]),
        ],
        Some(huaguo.clone()),
        &main,
        CH3,
        "20",
    );
    let _ = add_event(
        &mut events,
        "东海龙王上表玉帝",
        "东海龙王敖广上表玉帝,奏孙悟空欺虐龙宫、索兵器披挂。",
        vec![
            participant(&dragon_e, vec![]),
            participant(&jade, vec![]),
        ],
        Some(lingxiao.clone()),
        &main,
        CH3,
        "21",
    );
    let _ = add_event(
        &mut events,
        "秦广王赍地藏王菩萨表上奏",
        "秦广王赍地藏王菩萨表文上奏,言悟空大闹森罗、强销名号。",
        vec![
            participant(&yama, vec![]),
            participant(&jade, vec![]),
            participant(&dizang, vec![]),
        ],
        Some(lingxiao.clone()),
        &main,
        CH3,
        "22",
    );
    let _ = add_event(
        &mut events,
        "玉帝问出身,千里眼顺风耳答",
        "玉帝问妖猴出身,千里眼、顺风耳答三百年前天产石猴。",
        vec![
            participant(&jade, vec![]),
            participant(&qianli, vec![]),
            participant(&shunfeng, vec![]),
        ],
        Some(lingxiao.clone()),
        &main,
        CH3,
        "23",
    );
    let _ = add_event(
        &mut events,
        "太白金星建议招安,玉帝准奏",
        "太白金星建议招安授官,玉帝准奏,着文曲星官修诏。",
        vec![
            participant(&venus, vec![]),
            participant(&jade, vec![chg("决策", txt("招安"))]),
        ],
        Some(lingxiao.clone()),
        &main,
        CH3,
        "24",
    );
    let last_main = add_event(
        &mut events,
        "太白金星下界招安",
        "太白金星下界花果山宣诏,悟空随其上天。",
        vec![
            participant(&venus, vec![]),
            participant(&wukong, vec![
                chg("受招安", Value::Bool(true)),
                chg("位置", txt("天庭")),
            ]),
            participant(&four_monkeys, vec![]),
            participant(&monkeys, vec![]),
        ],
        Some(huaguo.clone()),
        &main,
        CH3,
        "25",
    );

    // 支线:在"勾销猴属生死簿"处分叉
    let side = story
        .Chain
        .Fork(&main, "支线·拒诏", events[branch_point].clone());
    side.SetHead(None);

    let side_event = add_event(
        &mut events,
        "拒诏自号齐天大圣",
        "测试支线:悟空拒绝招安,自号齐天大圣,与天庭对立。",
        vec![participant(&wukong, vec![
            chg("名号", txt("齐天大圣")),
            chg("天庭关系", txt("对立")),
        ])],
        Some(huaguo.clone()),
        &side,
        CH3,
        "26",
    );

    // 连接 Next / Last:主线 0..last_main,支线 side_event
    wire(&mut events, branch_point, side_event);

    // 分支头
    main.SetHead(Some(events[last_main].clone()));
    side.SetHead(Some(events[side_event].clone()));

    // 提交
    story
        .Chain
        .Commit(&main, events[last_main].clone(), "西游记 1-3 回主线");
    story
        .Chain
        .Commit(&side, events[side_event].clone(), "支线:拒诏");

    story.Events.extend(events);
    story
}

// ---------------------------------------------------------------- 辅助函数

fn place(name: &str, details: &str, coords: &[(&str, &str)]) -> Place {
    let mut p = Place::New(name);
    p.Details = details.into();
    for (k, v) in coords {
        p.Coordinates.insert((*k).into(), (*v).into());
    }
    p
}

fn participant(entity: &Arc<Entity>, changes: Vec<Change>) -> Participant {
    Participant {
        Entity: entity.clone(),
        Changes: changes,
    }
}

fn chg(key: &str, value: Value) -> Change {
    Change::Add {
        Key: key.into(),
        Value: value,
    }
}

fn txt(s: &str) -> Value {
    Value::Text(s.into())
}

fn lst(items: &[&str]) -> Value {
    Value::List(items.iter().map(|s| Value::Text((*s).into())).collect())
}

// ---------------- 原文片段(逐字引用,不再手写摘要) ----------------

const XIYOU_1: &str = include_str!("data/xiyou_1.txt");
const XIYOU_2: &str = include_str!("data/xiyou_2.txt");
const XIYOU_3: &str = include_str!("data/xiyou_3.txt");

/// 取原文中从 `start` 到 `end` 的逐字片段,并扩展到完整句子。
fn slice_between(text: &str, start: &str, end: &str) -> String {
    let sp = text
        .find(start)
        .unwrap_or_else(|| panic!("原文起点未找到: {start}"));
    let start_boundary = text[..sp]
        .rfind(|c: char| matches!(c, '。' | '！' | '？' | '；' | '\n'))
        .map(|i| i + text[i..].chars().next().unwrap().len_utf8())
        .unwrap_or(0);
    let ep = text[sp..]
        .find(end)
        .map(|i| sp + i + end.len())
        .unwrap_or_else(|| panic!("原文终点未找到: {end}"));
    let end_boundary = text[ep..]
        .find(|c: char| matches!(c, '。' | '！' | '？' | '；' | '\n'))
        .map(|i| ep + i + text[ep + i..].chars().next().unwrap().len_utf8())
        .unwrap_or(text.len());
    text[start_boundary..end_boundary].trim().to_string()
}

/// 每个事件对应的原文片段(直接取原文,避免二次改写造成信息丢失)。
/// 每个事件对应的原文片段(直接取原文,避免二次改写造成信息丢失)。
fn details_for(title: &str) -> String {
    match title {
        "天地开辟与花果山" => slice_between(XIYOU_1, "诗曰", "真个好山"),
        "石猴出世" => slice_between(XIYOU_1, "那座山正当顶上", "射冲斗府"),
        "玉帝命千里眼顺风耳观听" => slice_between(XIYOU_1, "惊动高天上圣", "不足为异"),
        "石猴山中生活" => slice_between(XIYOU_1, "那猴在山中", "寒尽不知年"),
        "群猴避暑嬉戏" => slice_between(XIYOU_1, "一朝天气炎热", "随洗濯"),
        "群猴溯涧寻源见瀑布" => slice_between(XIYOU_1, "一群猴子耍了一会", "挂帘帷"),
        "众猴约定入瀑拜王" => slice_between(XIYOU_1, "众猴拍手称扬道", "天遣入仙宫"),
        "石猴跃入瀑布发现水帘洞" => slice_between(XIYOU_1, "你看他瞑目蹲身", "水帘洞洞天"),
        "石猴领群猴入洞安家" => slice_between(XIYOU_1, "石猿喜不自胜", "方止"),
        "群猴拜石猴为美猴王" => slice_between(XIYOU_1, "石猿端坐上面", "称王称圣任纵横"),
        "美猴王享乐忽忧生死" => slice_between(XIYOU_1, "美猴王领一群", "天人之内"),
        "通背猿猴说三等人不伏阎王" => slice_between(XIYOU_1, "众猴闻此言", "送大王也"),
        "美猴王辞众编筏渡海" => slice_between(XIYOU_1, "次日，众猴果去采仙桃", "说破源流万法通"),
        "抵南赡部洲学人礼人话" => slice_between(XIYOU_1, "也是他运至时来", "八九年余"),
        "渡西海至西牛贺洲遇樵夫" => slice_between(XIYOU_1, "忽行至西洋大海", "你自去，自去"),
        "至斜月三星洞仙童引入" => slice_between(XIYOU_1, "猴王听说，只得相辞", "你跟我进来"),
        "拜见须菩提祖师" => slice_between(XIYOU_1, "这猴王整衣端肃", "你起来走走我看"),
        "祖师赐姓孙法名悟空" => slice_between(XIYOU_1, "你身躯虽是鄙陋", "且听下回分解"),
        "悟空洞中打杂六七年" => slice_between(XIYOU_2, "话表美猴王得了姓名", "倏六七年"),
        "祖师登坛讲道" => slice_between(XIYOU_2, "一日，祖师登坛高坐", "但凭尊师教诲"),
        "祖师问学何道,悟空拒术流静动" => slice_between(XIYOU_2, "三百六十旁门", "到底只成空耳"),
        "祖师打三下倒背手关门" => slice_between(XIYOU_2, "祖师闻言，咄的一声", "秘处传他道也"),
        "三更后门求法" => slice_between(XIYOU_2, "当日悟空与众等", "传与我长生之道罢"),
        "祖师传长生之妙道" => slice_between(XIYOU_2, "你今有缘，我亦喜说", "自己调息"),
        "三年后祖师说三灾利害" => slice_between(XIYOU_2, "却早过了三年", "到底不敢忘恩"),
        "祖师传七十二般变化" => slice_between(XIYOU_2, "此亦无难", "将七十二般变化都学成了"),
        "祖师传筋斗云" => slice_between(XIYOU_2, "忽一日，祖师与众门人", "此亦长生之美"),
        "悟空卖弄变松树" => slice_between(XIYOU_2, "一日，春归夏至", "惊动了祖师"),
        "祖师斥卖弄逐出师门" => slice_between(XIYOU_2, "祖师急拽杖出门", "只说是我自家会的便罢"),
        "悟空纵筋斗云回花果山" => slice_between(XIYOU_2, "悟空谢了，即抽身", "顷刻见东溟"),
        "群猴诉混世魔王欺虐" => slice_between(XIYOU_2, "悟空按下云头", "等我寻他去来"),
        "悟空至水脏洞挑战" => slice_between(XIYOU_2, "好猴王，将身一纵", "磊落凶模样"),
        "悟空与混世魔王交战" => slice_between(XIYOU_2, "猴王喝道", "应物随心"),
        "斩杀混世魔王烧水脏洞" => slice_between(XIYOU_2, "这悟空才去夺得他的刀来", "休怕"),
        "悟空带众猴回花果山述学道" => slice_between(XIYOU_2, "好猴王，念声咒语", "且听下回分解"),
        "悟空操演猴兵" => slice_between(XIYOU_3, "却说美猴王荣归故里", "无处可取"),
        "四老猴建议去傲来国取兵器" => slice_between(XIYOU_3, "正说间，转上四个老猴", "待我去来"),
        "悟空至傲来国施风搬兵器" => slice_between(XIYOU_3, "好猴王，即纵筋斗云", "俱回本处"),
        "群猴领兵器操演" => slice_between(XIYOU_3, "却说那花果山大小猴儿", "耍了一日"),
        "七十二洞妖王归顺" => slice_between(XIYOU_3, "次日，依旧排营", "日逐家习舞兴师"),
        "悟空嫌刀不趁手,四猴提龙宫" => slice_between(XIYOU_3, "美猴王正喜间", "等我去来"),
        "悟空入东海,龙王出迎" => slice_between(XIYOU_3, "好猴王，跳至桥头", "特来告求一件"),
        "龙王献三兵器皆不合" => slice_between(XIYOU_3, "龙王见说，不好推辞", "委的再无"),
        "龙婆龙女提定海神珍铁" => slice_between(XIYOU_3, "正说处，后面闪过龙婆、龙女", "送出宫门便了"),
        "悟空取定海神针得如意金箍棒" => slice_between(XIYOU_3, "老龙王依言", "碗口粗细"),
        "悟空索披挂,龙王擂鼓召三海龙王" => slice_between(XIYOU_3, "你看他弄神通", "鳖帅即来擂鼓"),
        "三海龙王凑披挂" => slice_between(XIYOU_3, "少时，钟鼓响处", "商议进表上奏不题"),
        "悟空回花果山展示金箍棒" => slice_between(XIYOU_3, "你看这猴王", "都来参贺"),
        "封四健将,结交六王" => slice_between(XIYOU_3, "此时遂大开旗鼓", "八百有余程"),
        "宴饮醉卧,被勾魂至幽冥界" => slice_between(XIYOU_3, "一日，在本洞分付四健将", "勾你来也"),
        "打杀勾死人,打入森罗殿" => slice_between(XIYOU_3, "猴王听说", "打将来了"),
        "十代冥王出迎报名" => slice_between(XIYOU_3, "慌得那十代冥王", "即请上殿查看"),
        "判官取生死簿,悟空查看" => slice_between(XIYOU_3, "悟空执着如意棒", "善终"),
        "勾销猴属生死簿" => slice_between(XIYOU_3, "我也不记寿数几何", "奏闻上天"),
        "悟空醒来告知众猴" => slice_between(XIYOU_3, "这猴王打出城中", "每日聚乐不题"),
        "东海龙王上表玉帝" => slice_between(XIYOU_3, "却表启那个高天上圣", "顿首谢去"),
        "秦广王赍地藏王菩萨表上奏" => slice_between(XIYOU_3, "下面又有葛仙翁天师启奏", "顿首谢去"),
        "玉帝问出身,千里眼顺风耳答" => slice_between(XIYOU_3, "大天尊宣众文武仙卿", "强销死籍也"),
        "太白金星建议招安,玉帝准奏" => slice_between(XIYOU_3, "言未已，班中闪出太白长庚星", "着太白金星招安"),
        "太白金星下界招安" => slice_between(XIYOU_3, "金星领了旨", "且听下回分解"),
        "拒诏自号齐天大圣" => {
            "（测试用假设支线，无原文对应；设定为悟空在勾销生死簿后拒绝招安、自号齐天大圣。）"
                .into()
        }
        other => panic!("事件 `{other}` 未配置原文片段"),
    }
}

#[allow(clippy::too_many_arguments)]
fn add_event(
    events: &mut Vec<Arc<Event>>,
    title: &str,
    summary: &str,
    participants: Vec<Participant>,
    location: Option<Arc<Place>>,
    branch: &Arc<Branch>,
    chapter: &str,
    order: &str,
) -> usize {
    let idx = events.len();
    events.push(Arc::new(Event::NormalEvent(NormalEvent {
        Id: crate::model::EventId::New(),
        Title: title.into(),
        Summary: summary.into(),
        Details: details_for(title),
        Participants: participants,
        Location: location,
        Time: Some(TimePoint::New().With("章回", chapter).With("回内序", order)),
        Source: GenerationSource::User,
        Status: EventStatus::Canon,
        Next: Vec::new(),
        Last: Vec::new(),
        Position: None,
        Branch: Some(branch.clone()),
    })));
    idx
}

fn link_entity(from: &mut Arc<Entity>, to: &Arc<Entity>, kind: &str, details: &str) {
    unique_mut(from).Relations.push(Relation {
        To: Arc::downgrade(to),
        Kind: kind.into(),
        Details: details.into(),
    });
}

fn link_place(from: &mut Arc<Place>, to: &Arc<Place>, kind: &str, details: &str) {
    unique_mut(from).Links.push(PlaceLink {
        To: Arc::downgrade(to),
        Kind: kind.into(),
        Details: details.into(),
    });
}

/// 连接主线与支线的 `Next` / `Last`(弱引用先连,强引用逆序回填)。
fn wire(events: &mut [Arc<Event>], branch_point: usize, side: usize) {
    let n = events.len();
    let targets = |i: usize| -> Vec<usize> {
        if i == branch_point {
            vec![i + 1, side]
        } else if i + 1 < side {
            vec![i + 1]
        } else {
            Vec::new()
        }
    };

    // 前驱(Weak):此时所有事件强引用唯一。
    for i in 0..n {
        for j in targets(i) {
            let prev = Arc::downgrade(&events[i]);
            if let Event::NormalEvent(e) = unique_mut(&mut events[j]) {
                e.Last.push(prev);
            }
        }
    }

    // 后继(Arc):逆序处理,子节点先完备,父节点再取唯一可变引用。
    for i in (0..n).rev() {
        let children: Vec<Arc<Event>> = targets(i).into_iter().map(|j| events[j].clone()).collect();
        if let Event::NormalEvent(e) = unique_mut(&mut events[i]) {
            e.Next = children;
        }
    }
}

/// 构建阶段获取唯一可变引用(单线程;Weak 不计入)。
fn unique_mut<T>(arc: &mut Arc<T>) -> &mut T {
    assert_eq!(Arc::strong_count(arc), 1, "构建阶段应只有一个强引用");
    // SAFETY: 断言保证没有其它强引用;构建阶段单线程、无并发升级 Weak。
    unsafe { &mut *(Arc::as_ptr(arc) as *mut T) }
}

fn title_of(event: &Event) -> &str {
    match event {
        Event::NormalEvent(e) => &e.Title,
        Event::EventChan(_) => "",
    }
}

fn find_entity<'a>(story: &'a Chapter, name: &str) -> &'a Entity {
    story
        .Entities
        .iter()
        .map(|e| &**e)
        .find(|e| e.Name == name)
        .unwrap_or_else(|| panic!("找不到实体 {name}"))
}

fn find_place<'a>(story: &'a Chapter, name: &str) -> &'a Place {
    story
        .Places
        .iter()
        .map(|p| &**p)
        .find(|p| p.Name == name)
        .unwrap_or_else(|| panic!("找不到地点 {name}"))
}

fn find_event<'a>(story: &'a Chapter, title: &str) -> &'a NormalEvent {
    story
        .Events
        .iter()
        .find_map(|e| match &**e {
            Event::NormalEvent(ne) if ne.Title == title => Some(ne),
            _ => None,
        })
        .unwrap_or_else(|| panic!("找不到事件 {title}"))
}

fn find_branch<'a>(story: &'a Chapter, name: &str) -> &'a Branch {
    story
        .Chain
        .Branches
        .iter()
        .map(|b| &**b)
        .find(|b| b.Name == name)
        .unwrap_or_else(|| panic!("找不到分支 {name}"))
}

fn temp_dir(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("storyforge_test_{}_{}", tag, std::process::id()))
}

fn count_json(dir: &Path) -> usize {
    fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("json"))
                .count()
        })
        .unwrap_or(0)
}

/// 递归排序 JSON 数组,抵消目录读取顺序带来的差异;用于比较两份记录是否等价。
fn canonical(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Array(items) => {
            let mut items: Vec<_> = items.iter().map(canonical).collect();
            items.sort_by_key(|v| v.to_string());
            serde_json::Value::Array(items)
        }
        serde_json::Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (k, v) in map {
                out.insert(k.clone(), canonical(v));
            }
            serde_json::Value::Object(out)
        }
        other => other.clone(),
    }
}

// ---------------------------------------------------------------- 测试

#[test]
fn journey_to_the_west_save_load_roundtrip() {
    let story = journey_to_the_west();
    let dir = temp_dir("xiyouji");
    let _ = fs::remove_dir_all(&dir);

    // 数据规模:覆盖第一至三回的主要行动
    assert!(story.Entities.len() >= 20, "实体太少:{},疑未覆盖原文", story.Entities.len());
    assert!(story.Places.len() >= 15, "地点太少:{}", story.Places.len());
    assert!(story.Events.len() >= 55, "事件太少:{},疑粒度不足", story.Events.len());
    assert_eq!(story.Chain.Branches.len(), 2);

    // 导出
    story.Save(&dir).expect("保存故事失败");
    assert!(dir.join("chapter.json").is_file(), "缺少 chapter.json");
    assert_eq!(count_json(&dir.join("entities")), story.Entities.len());
    assert_eq!(count_json(&dir.join("places")), story.Places.len());
    assert_eq!(count_json(&dir.join("events")), story.Events.len());
    assert_eq!(count_json(&dir.join("branches")), story.Chain.Branches.len());
    assert!(dir.join("rag").is_dir(), "应预留 rag 目录");

    // 导入
    let loaded = Chapter::Load(&dir).expect("加载故事失败");
    assert_eq!(loaded.Id, story.Id);
    assert_eq!(loaded.Title, story.Title);
    assert_eq!(loaded.TimeTypes.len(), 2);
    assert_eq!(loaded.Rules.len(), 8);
    assert_eq!(loaded.Settings.len(), 11);

    // 实体关系重建
    let wukong = find_entity(&loaded, "孙悟空");
    let master = wukong
        .Relations
        .iter()
        .find(|r| r.Kind == "师徒")
        .expect("缺少师徒关系");
    assert_eq!(master.To.upgrade().unwrap().Name, "须菩提祖师");
    let enemy = wukong
        .Relations
        .iter()
        .find(|r| r.Kind == "仇敌")
        .expect("缺少仇敌关系");
    assert_eq!(enemy.To.upgrade().unwrap().Name, "混世魔王");
    let treaty = wukong
        .Relations
        .iter()
        .find(|r| r.Kind == "结义")
        .expect("缺少结义关系");
    assert_eq!(treaty.To.upgrade().unwrap().Name, "六王");

    // 嵌套状态值:祖师传筋斗云时,神通列表应含长生/七十二变/筋斗云
    let skill = find_event(&loaded, "祖师传筋斗云");
    let w = skill
        .Participants
        .iter()
        .find(|p| p.Entity.Name == "孙悟空")
        .expect("缺少孙悟空参与者");
    let has_full_list = w.Changes.iter().any(|c| match c {
        Change::Add { Key, Value } => {
            Key == "神通" && matches!(Value, Value::List(items) if items.len() == 3)
        }
        _ => false,
    });
    assert!(has_full_list, "神通应包含长生、七十二变、筋斗云三项");

    // 地点连接重建
    let huaguo = find_place(&loaded, "花果山");
    assert_eq!(huaguo.Coordinates.get("洲").map(String::as_str), Some("东胜神洲"));
    let cave = huaguo
        .Links
        .iter()
        .find(|l| l.Kind == "通道")
        .expect("缺少花果山通道");
    assert_eq!(cave.Target().unwrap().Name, "水帘洞");

    // 事件链重建:地点 / 参与者 / 前后继 / 分支
    let ledger = find_event(&loaded, "勾销猴属生死簿");
    assert_eq!(ledger.Location.as_ref().unwrap().Name, "森罗殿");
    let names: Vec<&str> = ledger.Participants.iter().map(|p| p.Entity.Name.as_str()).collect();
    assert!(names.contains(&"孙悟空"));
    assert!(names.contains(&"判官"));
    assert!(names.contains(&"十代冥王"));
    assert!(names.contains(&"地藏王菩萨"));

    let mut next: Vec<String> = ledger.Next.iter().map(|e| title_of(e).to_string()).collect();
    next.sort();
    assert_eq!(next, vec!["悟空醒来告知众猴", "拒诏自号齐天大圣"]);

    let wake = find_event(&loaded, "悟空醒来告知众猴");
    assert_eq!(
        title_of(&wake.Last[0].upgrade().unwrap()),
        "勾销猴属生死簿"
    );
    assert_eq!(wake.Branch.as_ref().unwrap().Name, "主线");

    let side_event = find_event(&loaded, "拒诏自号齐天大圣");
    assert_eq!(side_event.Branch.as_ref().unwrap().Name, "支线·拒诏");

    // 分支结构重建
    let main = find_branch(&loaded, "主线");
    assert_eq!(
        main.Head().map(|e| title_of(&e).to_string()),
        Some("太白金星下界招安".into())
    );
    let side = find_branch(&loaded, "支线·拒诏");
    assert_eq!(side.ParentBranch().unwrap().Name, "主线");
    assert_eq!(
        side.Anchor().map(|e| title_of(&e).to_string()),
        Some("勾销猴属生死簿".into())
    );
    assert_eq!(
        side.Head().map(|e| title_of(&e).to_string()),
        Some("拒诏自号齐天大圣".into())
    );

    // 完整记录等价(忽略目录读取顺序)
    let before = canonical(&serde_json::to_value(story.ToRecord()).unwrap());
    let after = canonical(&serde_json::to_value(loaded.ToRecord()).unwrap());
    assert_eq!(before, after, "导出再导入后记录内容不一致");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn journey_to_the_west_in_memory_record_roundtrip() {
    let story = journey_to_the_west();
    let loaded = Chapter::FromRecord(story.ToRecord());

    assert_eq!(loaded.Id, story.Id);
    assert_eq!(loaded.Entities.len(), story.Entities.len());
    assert_eq!(loaded.Places.len(), story.Places.len());
    assert_eq!(loaded.Events.len(), story.Events.len());
    assert_eq!(loaded.Chain.Branches.len(), story.Chain.Branches.len());

    let before = canonical(&serde_json::to_value(story.ToRecord()).unwrap());
    let after = canonical(&serde_json::to_value(loaded.ToRecord()).unwrap());
    assert_eq!(before, after, "内存记录往返后内容不一致");
}

/// 覆盖性验收:三回都有事件,关键实体 / 地点 / 状态变化都在。
#[test]
fn journey_covers_original_three_chapters() {
    let story = journey_to_the_west();

    // 三回都有事件
    let mut chapters: Vec<String> = Vec::new();
    for e in &story.Events {
        if let Event::NormalEvent(ne) = &**e {
            if let Some(t) = &ne.Time {
                for r in &t.Records {
                    if r.Kind.Discribe == "章回" {
                        chapters.push(r.Value.clone());
                    }
                }
            }
        }
    }
    for ch in [CH1, CH2, CH3] {
        assert!(chapters.iter().any(|c| c == ch), "缺少章回事件:{ch}");
    }

    // 关键实体
    let entities: Vec<&str> = story.Entities.iter().map(|e| e.Name.as_str()).collect();
    for name in [
        "孙悟空",
        "须菩提祖师",
        "混世魔王",
        "东海龙王敖广",
        "南海龙王敖钦",
        "北海龙王敖顺",
        "西海龙王敖闰",
        "太白金星",
        "玉皇大帝",
        "千里眼",
        "顺风耳",
        "通背猿猴",
        "四老猴",
        "花果山猴群",
        "七十二洞妖王",
        "十代冥王",
        "判官",
        "勾死人",
        "六王",
        "仙童",
        "樵夫",
        "地藏王菩萨",
        "如意金箍棒",
        "生死簿",
    ] {
        assert!(entities.contains(&name), "缺少实体:{name}");
    }

    // 关键地点
    let places: Vec<&str> = story.Places.iter().map(|p| p.Name.as_str()).collect();
    for name in [
        "花果山",
        "水帘洞",
        "海上",
        "南赡部洲",
        "西牛贺洲",
        "灵台方寸山",
        "斜月三星洞",
        "烂桃山",
        "傲来国",
        "水脏洞",
        "东海",
        "东海龙宫",
        "幽冥界",
        "森罗殿",
        "天庭",
        "灵霄宝殿",
        "翠云宫",
    ] {
        assert!(places.contains(&name), "缺少地点:{name}");
    }

    // 关键状态变化
    let has = |title: &str, key: &str| {
        story.Events.iter().any(|e| match &**e {
            Event::NormalEvent(ne) if ne.Title == title => ne
                .Participants
                .iter()
                .any(|p| p.Changes.iter().any(|c| matches!(c, Change::Add { Key, .. } if Key == key))),
            _ => false,
        })
    };
    assert!(has("祖师传长生之妙道", "长生"));
    assert!(has("祖师传七十二般变化", "神通"));
    assert!(has("祖师传筋斗云", "神通"));
    assert!(has("悟空取定海神针得如意金箍棒", "兵器"));
    assert!(has("勾销猴属生死簿", "已销生死簿"));
    assert!(has("太白金星下界招安", "受招安"));
}

/// 原文保真:事件的 `Details` 必须是原文子串,并统计三回的原文覆盖率。
#[test]
fn journey_details_are_original_fragments() {
    let story = journey_to_the_west();

    for e in &story.Events {
        let Event::NormalEvent(ne) = &**e else {
            continue;
        };
        if ne.Title == "拒诏自号齐天大圣" {
            continue; // 测试支线,无原文
        }
        let chapter = ne
            .Time
            .as_ref()
            .and_then(|t| {
                t.Records
                    .iter()
                    .find(|r| r.Kind.Discribe == "章回")
                    .map(|r| r.Value.clone())
            })
            .unwrap_or_default();
        let text = if chapter.starts_with("第一回") {
            XIYOU_1
        } else if chapter.starts_with("第二回") {
            XIYOU_2
        } else {
            XIYOU_3
        };
        assert!(
            text.contains(&ne.Details),
            "事件 `{}` 的 Details 不是原文片段",
            ne.Title
        );
        assert!(
            ne.Details.chars().count() >= 10,
            "事件 `{}` 的原文片段过短",
            ne.Title
        );
    }

    for (name, text) in [("第一回", XIYOU_1), ("第二回", XIYOU_2), ("第三回", XIYOU_3)] {
        let details: Vec<&str> = story
            .Events
            .iter()
            .filter_map(|e| match &**e {
                Event::NormalEvent(ne)
                    if ne.Time.as_ref().is_some_and(|t| {
                        t.Records
                            .iter()
                            .any(|r| r.Kind.Discribe == "章回" && r.Value.starts_with(name))
                    }) =>
                {
                    Some(ne.Details.as_str())
                }
                _ => None,
            })
            .collect();

        let mut marks = vec![false; text.len()];
        for d in details {
            if let Some(i) = text.find(d) {
                for m in &mut marks[i..i + d.len()] {
                    *m = true;
                }
            }
        }
        let covered = marks.iter().filter(|b| **b).count();
        let ratio = covered as f64 / text.len() as f64;
        eprintln!("{name} 原文覆盖: {:.1}%", ratio * 100.0);
        assert!(
            ratio >= 0.60,
            "{name} 原文覆盖率过低: {:.1}%",
            ratio * 100.0
        );
    }
}

#[test]
fn empty_chapter_save_load() {
    let story = Chapter::New("空故事");
    let dir = temp_dir("empty");
    let _ = fs::remove_dir_all(&dir);

    story.Save(&dir).expect("保存空故事失败");
    let loaded = Chapter::Load(&dir).expect("加载空故事失败");

    assert_eq!(loaded.Id, story.Id);
    assert_eq!(loaded.Title, "空故事");
    assert!(loaded.Entities.is_empty());
    assert!(loaded.Places.is_empty());
    assert!(loaded.Events.is_empty());
    assert!(loaded.Chain.Branches.is_empty());

    let _ = fs::remove_dir_all(&dir);
}

/// 手动预览:把"原文"和"保存后的结构"写到 temp 目录,方便人工查看。
///
/// 运行:`cargo test dump_preview_to_temp -- --ignored --nocapture`
#[test]
#[ignore = "手动生成预览文件"]
fn dump_preview_to_temp() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("temp")
        .join("storyforge_xiyouji_preview");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("创建预览目录失败");

    let story = journey_to_the_west();

    // 原文:优先使用 temp/evidence 下抓取的完整原文
    let evidence = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("temp")
        .join("evidence");
    let mut original = String::new();
    for name in ["xiyou_1.txt", "xiyou_2.txt", "xiyou_3.txt"] {
        if let Ok(text) = fs::read_to_string(evidence.join(name)) {
            original.push_str(&text);
            original.push_str("\n\n");
        }
    }
    if original.is_empty() {
        original.push_str("(未找到 temp/evidence 原文;请先抓取 xiyou_1/2/3.txt)\n");
    }
    fs::write(root.join("原文.md"), original).expect("写原文失败");

    // 结构化提要:由 fixture 的事件生成,便于和原文对照
    let mut outline = String::from("# 西游记·第一至三回(结构化提要)\n\n");
    let mut current = String::new();
    for ev in &story.Events {
        if let Event::NormalEvent(ne) = &**ev {
            let chapter = ne
                .Time
                .as_ref()
                .and_then(|t| {
                    t.Records
                        .iter()
                        .find(|r| r.Kind.Discribe == "章回")
                        .map(|r| r.Value.clone())
                })
                .unwrap_or_default();
            if chapter != current {
                current = chapter.clone();
                outline.push_str(&format!("## {chapter}\n\n"));
            }
            outline.push_str(&format!("- **{}**:{}\n", ne.Title, ne.Summary));
        }
    }
    fs::write(root.join("原文摘要.md"), outline).expect("写结构化提要失败");

    // 事件 → 原文片段对照(证明 Details 是原文,不是二次改写)
    let mut mapping = String::from("# 事件 → 原文片段对照\n\n");
    let mut cur = String::new();
    for ev in &story.Events {
        if let Event::NormalEvent(ne) = &**ev {
            let chapter = ne
                .Time
                .as_ref()
                .and_then(|t| {
                    t.Records
                        .iter()
                        .find(|r| r.Kind.Discribe == "章回")
                        .map(|r| r.Value.clone())
                })
                .unwrap_or_default();
            if chapter != cur {
                cur = chapter.clone();
                mapping.push_str(&format!("## {chapter}\n\n"));
            }
            mapping.push_str(&format!("### {}\n\n{}\n\n", ne.Title, ne.Details));
        }
    }
    fs::write(root.join("事件原文对照.md"), mapping).expect("写原文对照失败");

    // 运行时结构 -> 目录(与 Chapter::Save 完全一致)
    story.Save(root.join("saved")).expect("保存故事结构失败");
    let record = serde_json::to_string_pretty(&story.ToRecord()).expect("序列化记录失败");
    fs::write(root.join("record.json"), record).expect("写 record.json 失败");

    let readme = format!(
        "西游记测试数据预览(第一至三回)\n\n\
         原文: {}\n\
         结构化提要: {}\n\
         事件原文对照: {}\n\
         保存结构: {}\n\
         汇总记录: {}\n\n\
         规模:实体 {} / 地点 {} / 事件 {} / 分支 {}\n",
        root.join("原文.md").display(),
        root.join("原文摘要.md").display(),
        root.join("事件原文对照.md").display(),
        root.join("saved").display(),
        root.join("record.json").display(),
        story.Entities.len(),
        story.Places.len(),
        story.Events.len(),
        story.Chain.Branches.len(),
    );
    fs::write(root.join("README.txt"), readme).expect("写 README 失败");

    println!("预览目录: {}", root.display());
}
