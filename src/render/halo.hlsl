Texture2D capTex : register(t0);

cbuffer Halo : register(b0) {
    float4 disc[4];
    float4 tint[4];
    float4 box;
    float count;
    float3 pad;
};

float4 vs_main(uint id : SV_VertexID) : SV_POSITION {
    float2 uv = float2((id << 1) & 2, id & 2);
    return float4(uv * float2(2.0, -2.0) + float2(-1.0, 1.0), 0.0, 1.0);
}

float4 ps_main(float4 pos : SV_POSITION) : SV_TARGET {
    float4 c = float4(0.0, 0.0, 0.0, 0.0);
    float2 at = pos.xy + box.xy;
    for (int i = 0; i < 4; i++) {
        if (i < (int)count) {
            float cover = saturate(disc[i].z - distance(at, disc[i].xy) + 0.5);
            float4 s = tint[i] * cover;
            c = s + c * (1.0 - s.a);
        }
    }
    float4 cap = capTex.Load(int3(int2(pos.xy), 0));
    return cap + c * (1.0 - cap.a);
}
