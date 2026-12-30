Texture2D bgTex : register(t0);
Texture2D rawTex : register(t1);
SamplerState bgSamp : register(s0);

cbuffer Params : register(b0) {
    float2 canvas_size;
    float2 notch_origin;
    float2 notch_size;
    float radius;
    float ear;
    float scale;
    float blur_sigma;
    float tint_alpha;
    float is_pill;
    float open_amt;
    float2 blur_dir;
    float reveal;
    float4 bubble;
    float goo;
    float thick;
    float2 unused;
};

struct VSOut {
    float4 pos : SV_POSITION;
    float2 uv  : TEXCOORD0;
};

VSOut vs_main(uint id : SV_VertexID) {
    VSOut o;
    float2 uv = float2((id << 1) & 2, id & 2);
    o.pos = float4(uv * float2(2.0, -2.0) + float2(-1.0, 1.0), 0.0, 1.0);
    o.uv = uv;
    return o;
}

float4 ps_blur(VSOut inp) : SV_TARGET {
    static const float OFF[5] = { 0.0, 1.38461538, 3.23076923, 5.10, 7.0 };
    static const float W[5]   = { 0.20, 0.25, 0.10, 0.038, 0.012 };
    float3 acc = bgTex.SampleLevel(bgSamp, clamp(inp.uv, 0.001, 0.999), 0).rgb * W[0];
    [unroll]
    for (int i = 1; i < 5; ++i) {
        float2 d = blur_dir * OFF[i];
        acc += bgTex.SampleLevel(bgSamp, clamp(inp.uv + d, 0.001, 0.999), 0).rgb * W[i];
        acc += bgTex.SampleLevel(bgSamp, clamp(inp.uv - d, 0.001, 0.999), 0).rgb * W[i];
    }
    return float4(acc, 1.0);
}

float sdBody(float2 lp) {
    float2 half_sz = notch_size * 0.5;
    float2 pos = lp - half_sz;
    if (is_pill > 0.5) {
        float r = min(radius, min(half_sz.x, half_sz.y));
        float2 q = abs(pos) - half_sz + r;
        return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
    } else {
        if (ear > 0.5 && lp.y < ear) {
            float ax = abs(pos.x);
            float tip = half_sz.x + ear;
            float d_side = ear - length(float2(ax - tip, lp.y - ear));
            return max(d_side, max(-lp.y, ax - tip));
        }
        float r_y = (lp.y > half_sz.y) ? min(radius, min(half_sz.x, half_sz.y)) : 0.0;
        float2 q = abs(pos) - half_sz + r_y;
        return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r_y;
    }
}

float sdBubble(float2 lp) {
    float r = min(bubble.z, bubble.w);
    return (length((lp - bubble.xy) / bubble.zw) - 1.0) * r;
}

float sdNotch(float2 lp) {
    float d = sdBody(lp);
    if (bubble.z <= 0.05) {
        return d;
    }
    float bub = sdBubble(lp);
    float k = 8.0 * scale * goo;
    if (k <= 0.01) {
        return min(d, bub);
    }
    float h = max(k - abs(d - bub), 0.0) / k;
    return min(d, bub) - h * h * k * 0.25;
}

float bubbleSide(float2 lp) {
    if (bubble.z <= 0.05) {
        return 0.0;
    }
    return saturate((sdBody(lp) - sdBubble(lp)) / (lerp(4.0, 8.0, goo) * scale));
}

float3 saturateColor(float3 c, float sat) {
    float luma = dot(c, float3(0.2126, 0.7152, 0.0722));
    return saturate(lerp(float3(luma, luma, luma), c, sat));
}

float3 frostAt(float2 px) {
    return bgTex.SampleLevel(bgSamp, clamp(px / canvas_size, 0.001, 0.999), 0).rgb;
}

float3 clearAt(float2 px) {
    return rawTex.SampleLevel(bgSamp, clamp(px / canvas_size, 0.001, 0.999), 0).rgb;
}

float shadowAlpha(float2 lp, float sh_top) {
    if (sh_top <= 0.001) {
        return 0.0;
    }
    float d = max(sdNotch(lp), 0.0);
    float t = saturate(1.0 - d / (8.0 * scale));
    float soft = t * t * t * 0.10 * open_amt;
    float u = saturate(1.0 - d / (2.0 * scale));
    float thin = u * u * 0.26;
    return (1.0 - (1.0 - soft) * (1.0 - thin)) * sh_top;
}

float4 glass_px(VSOut inp) {
    float2 p = inp.uv * canvas_size;
    float2 lp = p - notch_origin;
    float sdf = sdNotch(lp);
    float mask = saturate(0.5 - sdf);
    float sh_top = (is_pill > 0.5) ? 1.0 : smoothstep(0.0, (ear + 8.0) * scale, lp.y);

    if (mask <= 0.0001) {
        return float4(0.0, 0.0, 0.0, shadowAlpha(lp, sh_top));
    }

    float eps = max(0.75 * scale, 0.75);
    float2 grad = float2(
        sdNotch(lp + float2(eps, 0.0)) - sdNotch(lp - float2(eps, 0.0)),
        sdNotch(lp + float2(0.0, eps)) - sdNotch(lp - float2(0.0, eps))
    );
    float glen = length(grad);
    float2 nrm = (glen > 1e-4) ? (grad / glen) : float2(0.0, 1.0);

    float top_mask = (is_pill > 0.5) ? 1.0 : max(smoothstep(0.0, 16.0 * scale, lp.y), bubbleSide(lp));
    float drop = bubbleSide(lp);
    float meniscus = saturate(max(-sdf, 0.0) / (lerp(lerp(22.0, 28.0, thick), 9.0, drop) * scale));
    float height = sqrt(max(0.0, 1.0 - (1.0 - meniscus) * (1.0 - meniscus)));
    float rim_f = 1.0 - height;
    float flow = lerp(1.0, saturate(glen / (2.0 * eps)), goo);
    float ear_ease = (ear > 0.5) ? lerp(1.0, max(smoothstep(0.35 * ear, 1.35 * ear, lp.y), drop), abs(nrm.x)) : 1.0;
    flow *= ear_ease;
    float bend = pow(rim_f, 1.85) * top_mask * flow;
    float2 q = p - nrm * bend * lerp(lerp(24.0, 32.0, thick), 7.0, drop) * scale;

    float2 prism = nrm * flow * lerp(3.0, 1.5, drop) * scale * smoothstep(-lerp(6.0, 2.0, drop) * scale, 0.0, sdf);
    float sharp_mix = pow(rim_f, 0.8);
    float3 col = float3(
        lerp(frostAt(q + prism).r, clearAt(q + prism).r, sharp_mix),
        lerp(frostAt(q).g, clearAt(q).g, sharp_mix),
        lerp(frostAt(q - prism).b, clearAt(q - prism).b, sharp_mix)
    );

    col = saturateColor(col, 1.35);
    // Soft luminous glass body lift so the shape floats cleanly instead of looking flat and muddy.
    float glass_lift = 0.035 * (1.0 - saturate(tint_alpha));
    col = lerp(col, float3(1.0, 1.0, 1.0), glass_lift);
    col = lerp(col, float3(0.0, 0.0, 0.0), saturate(tint_alpha));

    // Continuous soft glass rim + inner specular glow driven by backdrop luminance.
    // Pill gets the full rim; notch fades the top edge out cleanly where it meets the screen top.
    float fresnel = smoothstep(-2.0 * scale, -0.5 * scale, sdf) * (1.0 - smoothstep(-0.15 * scale, 0.5 * scale, sdf));
    float3 rim_src = frostAt(p + nrm * 3.0 * scale);
    float rim_lum = dot(rim_src, float3(0.2126, 0.7152, 0.0722));
    float3 rim_col = lerp(float3(1.0, 1.0, 1.0), saturateColor(rim_src, 1.65), 0.35);
    float top_bias = smoothstep(0.2, -0.85, nrm.y);
    float rim_base = lerp(0.22, lerp(0.78, 1.0, top_bias), smoothstep(0.15, 0.85, abs(nrm.y)));
    float rim_top_fade = (is_pill > 0.5) ? 1.0 : max(smoothstep(0.0, 4.0 * scale, lp.y), bubbleSide(lp));
    float rim_on = rim_base * ((nrm.y < 0.0) ? top_mask : rim_top_fade);
    float halo = smoothstep(-lerp(5.5, 3.0, drop) * scale, -0.5 * scale, sdf);
    col = lerp(col, rim_col, halo * halo * (1.0 - fresnel) * (0.03 + 0.02 * top_bias + 0.16 * rim_lum) * rim_on);
    col = lerp(col, rim_col, fresnel * (0.14 + 0.04 * top_bias + 0.52 * rim_lum) * rim_on);

    float4 glass_pm = float4(col * mask, mask);
    if (mask < 0.999) {
        return glass_pm + float4(0.0, 0.0, 0.0, shadowAlpha(lp, sh_top)) * (1.0 - mask);
    }
    return glass_pm;
}

float4 ps_main(VSOut inp) : SV_TARGET {
    return glass_px(inp) * reveal;
}
